## Summary

Timeline leaves the window, here and on another machine's tab. Move to Backlog and Close as stale move to a ⋯ menu on the selected Triage card, with Undo (your pick A: one action row).

```text
tabs (this window)          Board · List · Graph · Triage · Backlog          (Timeline removed)
tabs (another machine's)    Home · Board · List · Graph · Triage · Backlog   (Timeline removed)
saved Timeline view         opens on Triage
selected Triage card        Do first · Pause · order arrows · ⋯
  ⋯                         Move to Backlog · Close as stale (with confirmation)
  Undo                      approved through an epic   → while the epic's approval applies
                            approved directly          → the guarded Approved withdrawal receipt; a message grant is never replayed
                            never approved             → Close as stale: Undo puts it in Backlog, not back open
                                                         Move to Backlog: no Undo; the receipt says how to bring it back
docket triage               keeps all its actions
README                      describes Triage and Pause
```

Tickets: docket-8xg.6
Design: docket-8xg.6 docket-q-59afa8287cbdba7f c013f77b58be481a7f91e338f15b4a7d5c68cbaf0127ba1011d4f989c2d70ee2 A: one action row
Visual change: docket-8xg.6/local-tab: Timeline and Still wanted leave this window; a saved Timeline view opens on Triage
Visual change: docket-8xg.6/remote-tab: Timeline leaves another machine's tab; Triage stays read-only
Visual change: docket-8xg.6/card-menu: Move to Backlog and Close as stale in the ⋯ beside Do first and Pause
Visual change: docket-8xg.6/undo: after moving the approved epic to Backlog, the strip offers Undo

## Try it

After install, open Triage, select an approved card and choose ⋯ → Move to Backlog or Close as stale. Confirm, then click Undo on the same strip. Open another machine's tab: Home and read-only Triage, no Timeline.

## Evidence

Captured: 5260beff53668fa7878947cecedd543758a5cdaa a51523b26813f23b5759e5eb26c1b99790b9c43f

Both sides come from regular builds in a private Sway session at 1600 × 1000, light theme, with the same made-up Harbor project, isolated Herdr and a stub forge.

| Change | Before | After |
| --- | --- | --- |
| docket-8xg.6/local-tab | ![before](https://github.com/rpmessner/docket/blob/9d4f790ce870c871bf2ef1c2a3209c5df4da32cb/docket-8xg.6/local-tab/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/9d4f790ce870c871bf2ef1c2a3209c5df4da32cb/docket-8xg.6/local-tab/build-after.png?raw=true) |
| docket-8xg.6/remote-tab | ![before](https://github.com/rpmessner/docket/blob/9d4f790ce870c871bf2ef1c2a3209c5df4da32cb/docket-8xg.6/remote-tab/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/9d4f790ce870c871bf2ef1c2a3209c5df4da32cb/docket-8xg.6/remote-tab/build-after.png?raw=true) |
| docket-8xg.6/card-menu | ![before](https://github.com/rpmessner/docket/blob/9d4f790ce870c871bf2ef1c2a3209c5df4da32cb/docket-8xg.6/card-menu/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/9d4f790ce870c871bf2ef1c2a3209c5df4da32cb/docket-8xg.6/card-menu/build-after.png?raw=true) |
| docket-8xg.6/undo | ![before](https://github.com/rpmessner/docket/blob/9d4f790ce870c871bf2ef1c2a3209c5df4da32cb/docket-8xg.6/undo/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/9d4f790ce870c871bf2ef1c2a3209c5df4da32cb/docket-8xg.6/undo/build-after.png?raw=true) |

Other states, after: closing a never-approved ticket as stale ![after](https://github.com/rpmessner/docket/blob/9d4f790ce870c871bf2ef1c2a3209c5df4da32cb/docket-8xg.6/extras/build-unapproved-close-receipt-after.png?raw=true), moving a never-approved ticket to Backlog ![after](https://github.com/rpmessner/docket/blob/9d4f790ce870c871bf2ef1c2a3209c5df4da32cb/docket-8xg.6/extras/build-unapproved-park-receipt-after.png?raw=true)

- **One departure from the ticket's "with Undo":** moving never-approved work to Backlog offers no Undo, and undoing its stale close puts it in Backlog instead of reopening it. Both receipts say what happens. This keeps the rule in `docs/specs/docket.md` that work never reopens without Go.
- Reproduced the missing Undo for directly approved work on main, and restored Go through the same action on this branch. Window tests cover both actions for directly approved, inherited and never-approved work, including message grants and saved views.
- The three local after pictures match the approved option A pixel for pixel.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the final commit, and `docket check` reported no errors.

## Merge Danger

**Door:** one-way

**Blast Radius:** window

Timeline and its code are deleted, with no way back to it; ticket data is unchanged. docket-boo.9 (Home replaces the Board), building now, edits the same tab lists.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
