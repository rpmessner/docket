## Summary

A new **Triage** tab beside Timeline: choose what goes first, and see what holds each choice up (your pick B, more room for First).

```text
Triage
  First (wide)      your order · each card lists its blockers (paused, needs approval, on deck) · "and N more"
  In turn           project order · long lists render only rows near the view
  Paused            what you paused and what it holds up
  strip (selected)  Not first · Pause · ↑ ↓ · ⋯
                    Waits for · N tickets: direct causes, then "and N other tickets"
                    Holds up · N tickets
  Pause             warns which First choice it holds up
  Undo              offered only where docket would allow the restore
```

Tickets: docket-8xg.3
Design: docket-8xg.3 docket-q-31df84b484387a9a 05392ae98edddd7f3424d6e7df791bc7d8753ea14cd40b10b36fad336c583176 B: more room for First
Visual change: docket-8xg.3/triage-tab: a Triage tab beside Timeline with First, In turn and Paused
Visual change: docket-8xg.3/blocker-reasons: each First card names what holds it up, using the same blocker read as Home
Visual change: docket-8xg.3/strip-actions: the selected card's strip offers Not first, Pause, reorder and ⋯, and lists what it waits for and holds up
Visual change: docket-8xg.3/pause-impact: pausing warns which First choice it holds up

## Try it

After install, open **Triage** beside Timeline. Select a First card to see what it waits for and what it holds up. Pause one of its blockers: the warning names the First choice. After confirming, the choice says "You paused this" with **Resume**, and the strip offers **Undo**. Moving a never-approved card to Backlog, or closing a standalone as stale, offers no Undo, since docket would refuse it without a new approval.

## Evidence

Captured: 6307c4ec76767c617582ca5edbb43e78435b4364 d692e41f94775471fd8900c9921519dfbff7b16a

Both sides come from regular builds in a private Sway session at 1600 × 1000, with made-up Harbor and Beacon projects, a private Herdr socket and a fake forge. Main has no Triage tab, so its before pictures show the Timeline it sits beside.

| Change | Before | After |
| --- | --- | --- |
| docket-8xg.3/triage-tab | ![before](https://github.com/rpmessner/docket/blob/49df2b480bfeaa7e01117db4003a62a184dcdfda/docket-8xg.3/triage-tab/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/49df2b480bfeaa7e01117db4003a62a184dcdfda/docket-8xg.3/triage-tab/build-after.png?raw=true) |
| docket-8xg.3/blocker-reasons | ![before](https://github.com/rpmessner/docket/blob/49df2b480bfeaa7e01117db4003a62a184dcdfda/docket-8xg.3/blocker-reasons/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/49df2b480bfeaa7e01117db4003a62a184dcdfda/docket-8xg.3/blocker-reasons/build-after.png?raw=true) |
| docket-8xg.3/strip-actions | ![before](https://github.com/rpmessner/docket/blob/49df2b480bfeaa7e01117db4003a62a184dcdfda/docket-8xg.3/strip-actions/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/49df2b480bfeaa7e01117db4003a62a184dcdfda/docket-8xg.3/strip-actions/build-after.png?raw=true) |
| docket-8xg.3/pause-impact | ![before](https://github.com/rpmessner/docket/blob/49df2b480bfeaa7e01117db4003a62a184dcdfda/docket-8xg.3/pause-impact/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/49df2b480bfeaa7e01117db4003a62a184dcdfda/docket-8xg.3/pause-impact/build-after.png?raw=true) |

Other states, after: paused, with Undo ![after](https://github.com/rpmessner/docket/blob/49df2b480bfeaa7e01117db4003a62a184dcdfda/docket-8xg.3/extras/build-paused-and-undo-head.png?raw=true), Backlog with no Undo ![after](https://github.com/rpmessner/docket/blob/49df2b480bfeaa7e01117db4003a62a184dcdfda/docket-8xg.3/extras/build-park-without-undo-head.png?raw=true), Close as stale with no Undo ![after](https://github.com/rpmessner/docket/blob/49df2b480bfeaa7e01117db4003a62a184dcdfda/docket-8xg.3/extras/build-close-without-undo-head.png?raw=true), narrow dark ![after](https://github.com/rpmessner/docket/blob/49df2b480bfeaa7e01117db4003a62a184dcdfda/docket-8xg.3/extras/build-narrow-dark-head.png?raw=true), large dark ![after](https://github.com/rpmessner/docket/blob/49df2b480bfeaa7e01117db4003a62a184dcdfda/docket-8xg.3/extras/build-large-dark-head.png?raw=true). On main, the reason Home gives for the same card ![before](https://github.com/rpmessner/docket/blob/49df2b480bfeaa7e01117db4003a62a184dcdfda/docket-8xg.3/extras/build-home-cause-main.png?raw=true)

- Rendered tests cover both refused Undos, an approved epic park that can be undone, and the strip's "and 4 other tickets" (red before the fix, green after).
- In the private session: keyboard and pointer reordered First, paused, resumed, undid and used the strip menu. A forced failed pause write was retried, then undone. Home and Triage named the same approval as the cause.
- Timing with 150 open tickets at 1600 × 1000: Triage medians 112–114 ms, Board 97–158 ms (command to paint), so no clear ordering.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the final commit, and `docket check` passed.
- Out of scope: dragging, epic drill-down and removing Timeline.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

A new tab and a blocker read shared with Home; docket's approval rules are unchanged. docket-euh.6 (#670), docket-euh.8 and docket-boo.6 touch nearby window code.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
