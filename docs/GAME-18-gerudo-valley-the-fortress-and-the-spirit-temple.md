# GAME-18: Gerudo Valley, the fortress, the desert and the Spirit Temple

**Goal:** Phase 18 of the [roadmap](ROADMAP.md): over the broken bridge into the valley, the carpenters
freed from the Thieves' Hideout and the Membership Card, the horseback archery and the Gerudo Training
Ground, the Haunted Wasteland and the Desert Colossus, Sheik's Requiem; the Spirit Temple as a child
(the Silver Gauntlets, Nabooru taken) and as an adult (the Mirror Shield, the sun's beams, Nabooru's
armour, Twinrova). Exit (ROADMAP's outline): the Spirit Medallion.

**Status:** built whole 2026-12-26; the hand test owed ([HAND-TESTS-OWED](HAND-TESTS-OWED.md)). The
phase starts from the preset `shadow-medallion` (Phase 17's exit). Surveyed and decided under the
standing order ("just keep working through this list"): the recommended call taken on each point.

| # | Milestone | Status |
|---|---|---|
| 1 | Gerudo Valley, the fortress and the hideout | built (2026-12-26), the hand test owed |
| 2 | The archery and the Training Ground | built (2026-12-26), the hand test owed |
| 3 | The wasteland, the colossus, the Requiem | built (2026-12-26), the hand test owed |
| 4 | The Spirit Temple, the child's side and the adult's | built (2026-12-26), the hand test owed |
| 5 | Twinrova and the Spirit Medallion (the exit) | built (2026-12-26), the hand test owed |

Scripts: `scripts\run\game-spirit.bat` (menu 211), `test-spirit.bat` (212), `sandbox-spirit.bat` (213).
[ADR 0106](adr/0106-the-desert-and-the-spirit-temple.md).

## The survey

Checked against the decomp and the original's pack: `ootx scene-info` on `spot09`, `spot12`,
`gerudoway`, `men`, `spot13`, `spot11`, `jyasinzou` and `jyasinboss`, every layer.

| Scene | What was missing | Notes |
|---|---|---|
| `spot09` (the valley), `tent` | horseback over the broken bridge, `En_Daiku` in the tent, `En_Mm2` | the bridge itself was Phase 13's |
| `spot12` (the fortress), `gerudoway` (the hideout) | `Bg_Spot12_Gate`, `_Saku`, `Door_Gerudo`, `En_Ge1`, `En_Ge2`, `En_Ge3`, `En_GeldB`, `En_Daiku`, `En_Yabusame_Mark` | layer 6 the capture (`gerudo-capture`); layer 5 is the credits (Phase 19) |
| `men` (the Training Ground) | `Bg_Menkuri_Eye`, `_Kaiten`, `_Nisekabe` | the rest are earlier phases' enemies |
| `spot13` (the wasteland) | `En_Po_Desert`, `En_Js`, `En_Jsjutan`, `En_Reeba`, the sandstorm | the Leevers come from `En_Encount1`, not from the scene's list |
| `spot11` (the colossus) | `Bg_Spot11_Bakudankabe`, `_Oasis`, `En_Xc` type 7, `En_Nb`, `En_Tr`, `Demo_Ext` | layers 4 and 5: the Requiem, Nabooru taken |
| `jyasinzou` (the temple) | the fourteen `Bg_Jya_*`, `Mir_Ray`, `Obj_Lightswitch`, `En_Anubice`, `_Fire`, `_Tag`, `En_Ik` | rooms 0 to 6 the child's, 15 to 26 the adult's |
| `jyasinboss` | `Demo_Ik`, `Boss_Tw` | rooms 0 and 1 Nabooru's armour, 3 Twinrova; layer 6 is the title demo's |
| `kenjyanoma` (the Chamber) | `En_Nb` (BACKLOG #110) | `CHAMBER_CS_SPIRIT` |
| Link | horseback archery, the Silver Gauntlets' exit scene, frozen by an ice trap | |

About 21,800 lines of C; Twinrova 5,449 of them.

### The calls

- **Five milestones,** the Gerudos and the horseback archery, and Twinrova, by helpers in worktrees of
  their own.
- **`En_Nb` whole:** Nabooru as a child meets her, taken, in the Chamber, and at the ending.
- **The Training Ground whole,** its Ice Arrows' chest too; the arrow itself waits with the magic arrows.
- **The Running Man in the tent, not the one in the field:** `En_Mm` (the Bunny Hood) comes with the
  masks in Phase 20.
- **No fight is scripted,** nor the hideout's or the temple's route: a start in each room.

## What was built

**Milestone 1**
- **The valley and the fortress:** the broken bridge jumped on Epona, the guards who throw Link into the
  cell (the text, the way out by the hookshot), the four carpenters and the thieves who keep them, the
  Membership Card, the gate to the desert and its keeper.
- **The Running Man** in the carpenters' tent, and at the end of his race on the Lost Woods' bridge.

**Milestone 2**
- **The archery on Epona:** the ride, the targets, the pots, the score, its prizes at 1,000 and 1,500.
- **The Training Ground:** the turning eye statue, the false walls, the eleven rooms' locks and rupees.

**Milestone 3**
- **The sandstorm** (`oot_game::sandstorm`), drawn over the wasteland, the colossus and Nabooru's
  capture.
- **The wasteland:** the Poe who guides, the carpet and its merchant, the Leevers small and big.
- **The colossus:** the oasis and its fairies, the wall to bomb, Sheik's Requiem.

**Milestone 4**
- **The temple's set pieces:** the chains and lifts, the sun blocks, the boulders, the cobra mirrors, the
  great mirror and the beams of light the Mirror Shield turns (`Mir_Ray`), the sun switches, the
  goddess's face that breaks, the sliding wall, the crumbling platform.
- **Anubis,** who moves as Link does; **the Iron Knuckles;** **Nabooru** in the child's half and taken
  by the witches; the Silver Gauntlets on the hand outside.

**Milestone 5**
- **Nabooru's Iron Knuckle** and what's under the armour; **Twinrova:** Koume and Kotake, the blasts
  the shield takes and turns, the two made one, their farewell.
- **The way out:** the colossus by the blue warp, Nabooru's medallion.

**Shared:** one-points 3410, 3430, 3440, 3450, 4120, 4150, 4160, 4170; six scenes' draw configs;
`Demo_6K`'s types 3 to 11.

**The presets** `gerudo-valley`, `gerudo-card`, `spirit-child`, `spirit-temple`, `spirit-mirror`,
`spirit-boss-beaten`, `spirit-medallion`. **The runs** `gerudo-capture`, `requiem`, `requiem-warp`,
`nabooru-captured`, `spirit-boss`, `spirit-medallion`.

## Results

- `requiem`: 1,865 frames from the colossus's gate to the song learned. `nabooru-captured`: 1,442 frames.
  `spirit-medallion`: 2,588 frames from the heart to Link free at the colossus.
- Tests: `spirit_runs` 6, `jya_objects` 21, `gerudo_objects` 20, `gerudos` 16, `en_geldb` 11,
  `en_daiku` 8 (the Running Man's 2 with them), `en_ik` 18, `boss_tw` 18, `archery` 5, `en_reeba` 4,
  `bg_spot06_objects` 6, `ice_trap` 1, `climb` 3, `dyna_sources` 1.
- Goldens: 35 new cases. 13 of the 559 earlier hashes changed, each proved
  ([golden/README.md](../golden/README.md)).
- Every actor placed or spawned in the phase's scenes is ported.

## Corrections and findings

Mistakes of earlier phases, found here and put right:

- **An adult's Lake Hylia was never drained** (GAME-16 said it was). The water stood full, and the
  Water Temple's gate couldn't be opened: `Bg_Spot06_Objects`'s adult half was a placeholder. The lake
  is low now, the lock is pulled with the hookshot in Iron Boots, the gate rises, and the water comes
  back as Sheik speaks.
- **An ice trap did nothing.** It freezes Link now, with the chest's smoke.
- **Link never grabbed a ladder or vines in mid-air:** one call was missing in Player.
- **Bg actors that turn or move had their first place in the collision,** 107 kinds of them, since
  GAME-06: what looks at a DynaPoly actor's transform (`sync_dyna_sources`) reads this frame's now.
- **Three effects' colours lacked their LOD fraction** (0x80): the Song of Storms' rain, both Poes'
  souls.
- **The HUD while riding** showed what the C hides: the hearts, the magic and the rupees fade out; B
  holds the bow or nothing.
- **The Requiem's landing and wind** were only logged.

From the C:

- **`@bug (game)`s kept,** each in its module's docs: a Leever without a spawner would never go, and
  drop something every frame; Twinrova's shield charge compares with 32678 for 32768; a purple guard's
  400-frame stun is cut to 144; a thief's ranged dodge compares 600 with a square root; one of the
  archery hostess's texts can't be reached; Anubis is home as soon as he's within 3 on either axis.

## Known gaps

- **The magic arrows and the spells** aren't in: the Ice Arrows' chest gives them, the bow doesn't shoot
  them; Din's Fire on an Anubis.
- **No rumble** (BACKLOG #115): the thieves, the Iron Knuckles, Twinrova.
- **A thief's swords** are missing from her exported `.glb` only.
- **Not seen in a picture yet:** the heart on Twinrova's pillar, a sister hit by the beam turned.

## How to check

```
scripts\run\test-spirit.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-spirit.bat
```

## By hand

`scripts\run\game-spirit.bat` (menu 211). WASD the stick (Shift walks), Space A, E B, Q Z, R R, J
C-Left, K C-Down, L C-Right, I C-Up, Enter Start; what's on the C buttons is at the top of the script.

**The valley and the fortress**
1. **Empty**: the bridge out: over it on Epona, both ways, and with the Longshot. Falling into the river.
2. **`fortress`**: seen by a purple guard, and by the white one on lookout: thrown into the cell. An
   arrow stuns them. **`captured`**: out by the hookshot.
3. **`cells`**, **`cell2`**, **`cell3`**, **`cell4`**: a thief's fight: her block, her spin, being
   carried off by it; the key, the cell, the carpenter. After the fourth: the Membership Card.
4. **`bridge`**: mended, to stand on and ride over. **`tent`**: the four, and the Running Man: yes to
   his race (the clock counts up), then to the Lost Woods' bridge.
5. **`gate`**: the keeper opens the way to the desert.

**The games**

6. **`archery`**: the ride, the targets and pots, the score, the arrows; prizes at 1,000 and 1,500; the
   music at the end. **The HUD while riding**, here and anywhere else on Epona.
7. **`training`**, then **`stalfos`**, **`boulders`**, **`wolfos`**, **`eye`** (its four eyes as it
   turns), **`torches`**, **`lizalfos`**, **`maze`**, **`pool`**, **`likelikes`** (one of its chests is an
   ice trap).

**The desert**

8. **`wasteland`**: the storm, the flags, the river of sand (the Hover Boots or the Longshot).
   **`carpet`**: the merchant. The Poe followed with the Lens.
9. **`colossus`**: **the Leevers**: up round Link, hit, bounced off the shield, the boomerang's and the
   hookshot's stun; ten killed bring the big one. The oasis (the Song of Storms), the wall to bomb.
10. **`requiem`**: Sheik, her landing and the wind; then the Requiem anywhere.

**The Spirit Temple, a child**

11. **`child`**: Nabooru by the hole; through it. **`armos`**, **`childanubis`**, **`sunblock`** (the sun
    let in, the block's face lit), **`statue`**, **`beamos`**.
12. **`knuckle1`**: the Iron Knuckle: slow in armour, running without it; the axe stuck in a pillar, the
    throne broken; the Silver Gauntlets. **`nabooru`**: the witches take her; the storm.

**The Spirit Temple, an adult**

13. **`temple`**: the silver block. **`rollers`**, **`cobra`** (the mirrors turned), **`anubis`** (fire
    turned on him), **`beam`** (the shield turns the light on the sun switches), **`knuckle2`**: the
    Mirror Shield.
14. **`slidewall`**, **`topmirror`** (the great mirror: down the hall it goes), **`lift`** (the goddess's
    face lit till it breaks), **`bossdoor`**.
15. **`naknuckle`**: Nabooru's armour, its intro and its end. **`boss`**: the sisters: each one's blast
    turned on the other; frozen, burnt; then the two as one: three of a kind into the shield, and out;
    the hookshot to her; the sword. The farewell.
16. **`beaten`**: the heart, the warp, Nabooru and the medallion, the colossus.

**Earlier places, changed here**

17. **Lake Hylia as an adult** (`game-water-temple.bat lake`): nearly dry; sink in the Iron Boots, the
    hookshot at the fish-shaped lock over the gate, the gate rising.
18. **A ladder or vines** jumped at: Link holds on.
19. **The Song of Storms' rain, a Poe's soul:** their colour.
20. **The Shadow Temple's crushers** and anything that carries or crushes Link as it turns.

## Phase 18's end (the exit review, 2026-12-26)

- **Exit met, headless:** the Spirit Medallion (`spirit-medallion`), Link free at the colossus.
- **Owed:** the whole phase's hand test.
- **Phase 19** (Ganon's Castle and the ending) starts from the preset `spirit-medallion`.
