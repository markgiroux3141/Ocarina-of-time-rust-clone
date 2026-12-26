# 0103: The Fire Temple

- **Status:** accepted, built in GAME-15 (2026-12-25)
- **Date:** 2026-12-25
- **Builds on:** [ADR 0100](0100-inside-the-forest-temple.md) and
  [ADR 0102](0102-the-poe-sisters-phantom-ganon-and-the-forest-medallion.md) (how a temple is built),
  [ADR 0073](0073-death-mountain-trail-goron-city-and-the-bracelet.md) (`En_Go2`'s child half).

## Context

Phase 15 (GAME-15), the whole of it: Death Mountain as an adult, the Fire Temple, the Megaton Hammer,
Volvagia, the Fire Medallion. Most of the temple hangs on one object (`object_hidan_objects`) and on
the hammer, so its milestones were built together, the enemies and the boss by two helpers in
worktrees of their own.

## Decision

1. **Every overlay whole:** the fourteen `Bg_Hidan_*` (what they share in `bg_hidan.rs`),
   `Obj_Warp2block`, `Bg_Spot17_*`, `Efc_Erupc`, `En_Fd`, `En_Fw`, `En_Fd_Fire`, `En_Bw`,
   `Door_Killer`, `En_Yukabyun`, `Boss_Fd`, `Boss_Fd2`, `En_Vb_Ball`, `Bg_Vb_Sima`; `En_Go2`'s adult
   half with it. `Demo_Du` has the medallion; the rest is Phase 19's.
2. **The hammer's shock is a request:** Player can't reach the actor context while it updates, so it
   asks (`PlayRequest::HammerShock`) and the play state sets `actorCtx.unk_02` to 4 once Link's
   update is over.
3. **Volvagia's two bodies share one state** through the parent handle, as the C's cast does. What his
   draw writes to the game (the spheres, `headPos`, the bones) runs in his update's end
   (`draw_update`), so a headless run is the same.
4. **His body is one mesh per number of segments still in their skin,** under 18 bones: the C draws a
   list a segment that reads the vertices of the one before.
5. **A scene's draw config can set a buffer's own colours each frame** (the crater's glow sways): the
   import marks them as the draw's, on a segment of their own (`PRE_SEGMENT`).
6. **No fight is scripted** (as ADR 0102). The debug starts stand in the room before each thing to see.
7. **Slippery slopes** (`FLOOR_EFFECT_1`): `Player_HandleSlopes` and `Player_Action_SlideOnSlope`
   whole, a gap since the first milestones; the Water Temple needs them.
8. **Pack format 40** (`out/data33`).

## Consequences

- The Fire Temple can be played from Goron City to the medallion.
- Everything that waited for the hammer is in: BACKLOG #72, #73, #76, #82 and #86 are closed.
- `Obj_Warp2block`, `En_Bw` and the hammer are in for Phases 16 to 19.
- `fire-medallion` is Phase 16's start.
