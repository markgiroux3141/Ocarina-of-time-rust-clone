# GAME-15: The Fire Temple

**Goal:** Phase 15 of the [roadmap](ROADMAP.md): adult Link on Death Mountain gets the Goron Tunic
from Link the Goron, learns the Bolero of Fire from Sheik in the crater, and clears the Fire Temple:
the Gorons' cages, the Flare Dancers, the Megaton Hammer, Volvagia. The blue warp gives the Fire
Medallion (Darunia in the Chamber). Exit (ROADMAP's outline): the Fire Medallion.

**Status:** built whole 2026-12-25; the hand test owed ([HAND-TESTS-OWED](HAND-TESTS-OWED.md)). The
phase starts from the preset `forest-medallion` (Phase 14's exit). Surveyed and decided under the
standing order ("just keep working through this list"): the recommended call taken on each point.

| # | Milestone | Status |
|---|---|---|
| 1 | Death Mountain as an adult and the Bolero of Fire | built (2026-12-25), the hand test owed |
| 2 | The temple's front: the lava room, the set pieces, the first Flare Dancer | built (2026-12-25), the hand test owed |
| 3 | The upper temple and the Megaton Hammer | built (2026-12-25), the hand test owed |
| 4 | Volvagia and the Fire Medallion (the exit) | built (2026-12-25), the hand test owed |

Scripts: `scripts\run\game-fire.bat` (menu 202), `test-fire.bat` (203), `sandbox-fire.bat` (204).
[ADR 0103](adr/0103-the-fire-temple.md).

## The survey

Checked against the decomp (52a510f) and the original's pack: `ootx scene-info` on every layer of
`spot16`, `spot17` and `spot18` an adult meets, on `HIDAN` (one setup, 27 rooms) and `FIRE_bs`.

### The scenes

| Scene | What was missing | Notes |
|---|---|---|
| `spot18` (Goron City) | `En_Go2`'s adult half: Link the Goron (type 1) | rolls round the city until a bomb stops him; his answers give the Goron Tunic (`INFTABLE_109`, `_10C`) |
| `spot16` (Death Mountain Trail) | Biggoron (type 2) | the trade: the broken sword, the eye drops, the claim check |
| `spot17` (the crater) | `En_Xc` type 7 (the Bolero), `Bg_Spot17_Funen`, `Bg_Spot17_Bakudankabe`, `Efc_Erupc` (after the temple) | the heat's timer without the Goron Tunic was ported in Phase 9 |
| `HIDAN` (the Fire Temple) | the table below | |
| `FIRE_bs` (Volvagia's room) | `Boss_Fd`, `Boss_Fd2`, `En_Vb_Ball`, `Bg_Vb_Sima` | |
| `spot01` (Kakariko) | `Efc_Erupc` | layer 7: `gKakarikoVillagePostFireTempleCs`, the mountain's cloud gone |
| `kenjyanoma` (the Chamber) | `Demo_Du` 0 (Darunia's medallion; BACKLOG #110) | `CHAMBER_CS_FIRE` |

**The Fire Temple's rooms** (the original's):

| Room | Unported | Key contents |
|---|---|---|
| 0 the entrance | `Bg_Hidan_Dalm` ×3 | the totem that only the hammer moves, before the locked door to room 15 and the boss key's Goron |
| 1 the lava room | `Bg_Hidan_Sima` ×7, `Bg_Hidan_Rock` ×2, `Obj_Warp2block` ×2, `Bg_Hidan_Kowarerukabe` | 9 Red Bubbles, 4 Fire Keese; four ways out |
| 2 the boss's door | `Bg_Hidan_Kousi`, `Bg_Hidan_Hrock`, a caged Goron | Darunia; a small key |
| 3 | `En_Fd` (with `En_Fw`, `En_Fd_Fire`), `Bg_Hidan_Curtain` | the first Flare Dancer; bombs |
| 4 | `En_Bw` ×2, a caged Goron, `Bg_Hidan_Curtain` | a small key |
| 5 the boulder maze | `En_Bw` ×3, `Bg_Hidan_Fslift`, `Bg_Hidan_Kowarerukabe` ×2, 2 caged Gorons | 6 `En_Goroiwa`; two small keys; the scarecrow |
| 6, 7 | | silver rupees; a Gold Skulltula |
| 8 | `Bg_Hidan_Curtain` | up from the scarecrow: 200 rupees |
| 9 | | |
| 10 the maze of flames | 33 `Bg_Hidan_Firewall`, 2 `Bg_Hidan_Sekizou`, 2 `Bg_Hidan_Rsekizou`, 2 `Bg_Hidan_Hrock`, `Bg_Hidan_Fwbig`, 3 `Door_Killer` | |
| 11 | a caged Goron, `Obj_Warp2block` ×2 | a small key |
| 12, 13 the tower's top | `Bg_Hidan_Dalm` ×2, `Bg_Hidan_Hrock`, `Bg_Hidan_Curtain` | **the Megaton Hammer** (chest 5), behind a flame out for a time |
| 14 the hammer's stairs | `Bg_Hidan_Hamstep` | the steps fall one after another |
| 15 | `En_Bw` ×4 | cleared, back to the entrance |
| 16 | `Bg_Hidan_Fwbig` | the great wall of fire that follows Link; the map |
| 17 | a caged Goron | **the boss key** |
| 18, 19 | `En_Yukabyun` ×5, ×8 | a Like Like each |
| 20, 22, 23 | a caged Goron each | small keys |
| 21 | `Bg_Hidan_Rock` | the stone block that rides a flame |
| 24 | `En_Fd`, `Bg_Hidan_Syoku` | the second Flare Dancer, on a lift |
| 25 | | the compass |
| 26 | | the way into Volvagia's room |

### Sizes

About 13,500 lines of C: the fourteen `Bg_Hidan_*` 3,960, the
crater's and `Obj_Warp2block` 850, the enemies 3,410 (`En_Fd` 975, `En_Bw` 934, `Door_Killer` 538,
`En_Fw` 506, `En_Fd_Fire` 292, `En_Yukabyun` 169), Volvagia 4,070 (`Boss_Fd` 2,217, `Boss_Fd2`
1,352, `En_Vb_Ball` 331, `Bg_Vb_Sima` 169); `En_Go2`'s adult half, `Demo_Du`'s medallion and
`En_Xc`'s type 7 about 1,200 more; the hammer in `z_player.c`.

### The calls

- **`En_Go2` whole:** Biggoron's trade included, not left for Phase 20: it's the same functions.
- **`Demo_Du` only as far as the medallion:** Ganon's Chamber and the credits stay in Phase 19 (#83).
- **No fight is scripted.** The Flare Dancers, the slugs and Volvagia are tested state by state; the
  runs stop where a fight starts.
- **The temple's keys and mazes are the hand test's,** from a start in each room.

## What was built

**Milestone 1**
- **`En_Go2`'s adult half:** Link the Goron rolling, stopped and spoken to; Biggoron, his eyes, the
  trade and the days he takes; the caged Gorons and their hints. One-points 4190 and 4200.
- **`En_Xc` type 7:** Sheik on the crater's bridge: the flame, the lesson, the Bolero.
- **The crater:** the smoke (`Bg_Spot17_Funen`), the wall to bomb (`Bg_Spot17_Bakudankabe`), the
  eruption (`Efc_Erupc`), its draw config.

**Milestones 2 and 3**
- **The fourteen `Bg_Hidan_*`** and `Obj_Warp2block`, whole; what they share is in `bg_hidan.rs`.
  One-points 3290 to 3360: the cages, the totem, the falling stairs, the flames, Darunia.
- **The enemies:** the Flare Dancer with its core and flames, the Torch Slug, the false door and its
  pieces, the flying floor tile. The hookshot now pulls an enemy's core out
  (`Actor_SwapHookshotAttachment`), and A takes hold of a false door (`PLAYER_DOORTYPE_FAKE`).
- **The Megaton Hammer:** its shock on the ground (Link's quake, `actorCtx.unk_02` for four frames),
  its rebound off a wall, its wave. The Tektites, Deku Babas, slugs, Flare Dancers and a signpost's
  pieces feel it.
- **The temple's draw config** (`SDC_FIRE_TEMPLE`).
- **Slippery slopes** (`Player_HandleSlopes`, `Player_Action_SlideOnSlope`): Link slides down the banks
  of Death Mountain, the crater and Kokiri Forest, and is pushed down them as he climbs.

**Milestone 4**
- **Volvagia:** `Boss_Fd` in the air, `Boss_Fd2` out of his holes, the rocks and bones, the platform,
  his title card.
- **The way out:** the warp for an adult to Kakariko, the mountain's cloud gone, `Demo_Du`'s Fire
  Medallion, back to the crater.

**The presets** `fire-temple`, `fire-hammer`, `fire-boss-beaten`, `fire-medallion`. **The runs**
`bolero`, `bolero-warp`, `fire-temple`, `fire-darunia`, `fire-hammer`, `fire-boss`, `fire-medallion`.

## Results

- `fire-medallion`: the heart 650, into the warp 731, Kakariko 936, the Chamber 1,290, free again in
  the crater.
- Tests: `fire_runs` 7, `hidan_objects` 15, `crater_objects` 3, `en_go2_adult` 4, `en_xc` 15,
  `demo_du` 7, `en_fd` 13, `en_bw` 8, `door_killer` 7, `boss_fd` 20, `hammer` 2, `slopes` 2.
- Goldens: 26 new cases (33 hashes); none of the earlier ones changed.
- Every actor of the Fire Temple, Volvagia's room and the crater is ported.

## Corrections and findings

- **The Bolero needs the crater's first-visit scene over:** the run waits for it.
- **Sheik never fades by her cue** in the Bolero: the flame takes Sheik with it at frame 1249, the cue
  that would do it is at 1281.
- **The totem takes the hammer only on its two sides** (its collider's, x ±30.5): from the front Link
  is thrown back.
- **One-point 4200 is Biggoron's** (the eye drops, or woken), not Link the Goron's.
- **`En_M_Thunder`'s read past its tables is as assumed:** the ROM's data has the spin's flags, the
  jump's, then `sSfxIds` (BACKLOG #86 closed).
- **`@bug (game)`s kept,** each in its module's docs: the mini boss' music is stopped by the door, not
  by the Dancer; the core's first run animation is left at once; the hammer's jump attack does nothing
  to a false door; `Bg_Vb_Sima`'s tilt is cast to an integer before it's scaled, so the platform only
  shakes along z; Volvagia's embers use 150 of his 180 slots.

## Known gaps

- **No rumble** anywhere in the game (BACKLOG #115).
- Darunia after Ganon and in the credits (#83, Phase 19).

## How to check

```
scripts\run\test-fire.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-fire.bat
```

## By hand

`scripts\run\game-fire.bat` (menu 202). WASD the stick (Shift walks), Space A, E B, Q Z, R R, J
C-Left (the hookshot), K C-Down (the bow; **the hammer** from `dancer` on), L C-Right (the ocarina),
I C-Up, Enter Start.

1. **`city`**: the Goron rolling round: a bomb in his way stops him. Talk to him: the tunic.
2. **`biggoron`**: his size, his eyes, his talk.
3. **`bolero`** (in the Kokiri Tunic): the heat's timer and the tunic's words. Down to the bridge:
   Sheik, the lesson, the flames. Then the Bolero anywhere: the warp to the crater.
4. **Empty**: the temple's door and its first room. **`darunia`**: his words, off through the door.
5. **`lava`**: the rising stone blocks and the lava floor's islands, the Red Bubbles, the Song of Time
   blocks.
6. **`dancer`**: the Flare Dancer: pull its core out with the hookshot, then a bomb, then the hammer;
   chase the core with the sword. Its colours, the blue flames when near, the last explosion, the
   bars open and the music ends.
7. **`slugs`**: the first blow puts the flame out; blue, it flees and catches again; a leap onto the
   shield; the hammer on the ground turns them over.
8. **`tiles`**: the floor tiles one after another, on the shield; the Like Like behind Link.
9. **`boulders`**: the boulders with the camera from above; the walls to bomb; two caged Gorons: the
   switch, the bars, what they say.
10. **`wall`**: the wall of fire that follows Link over the grating.
11. **`maze`**: the flames that spring up as Link nears; the turning statue's fire; the great pillar
    that falls. **`doors`**: open a false door; cut one with the sword; the hammer or a bomb on one;
    the third has a real way behind it.
12. **`pillar`**: the switch puts the flame out for a time: up to the chest before it's back.
    **`steps`**: strike the top step with the hammer: they fall in turn.
13. **`dancer2`**: the second Flare Dancer; its table goes up after.
14. **`totem`**: the hammer on the totem from its side: a piece at a time.
15. **The hammer anywhere:** the swing, the jump, the quake, against a wall; on Tektites and on a
    signpost cut in pieces.
16. **Steep banks** (Death Mountain Trail below Goron City, the crater's walls): Link slides down, on
    his back or his belly by the way he faced, dust and a hiss; climbing, he's held back.
17. **`boss`**: the first intro; die or leave and come back: the short one. The hammer on his face,
    then the sword; the hookshot while he's stunned. The holes that are only a feint, the claws, the
    fire, the chase, the rocks from the ceiling. The sound throughout. His death to the skull, the
    heart and the warp.
18. **`beaten`**: the heart, the warp, Kakariko's mountain, Darunia and the medallion, the crater.

## Phase 15's end (the exit review, 2026-12-25)

- **Exit met, headless:** the Fire Medallion (`fire-medallion`), Link free in the crater.
- **Owed:** the whole phase's hand test.
- **Phase 16** (the Ice Cavern and the Water Temple) starts from the preset `fire-medallion`.
