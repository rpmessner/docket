## Summary

Click an epic on Home to see the same lanes with only its tickets, then go back to the same place (your pick B: Home filter).

```text
Home, filtered to one epic
  ‹ Home [Esc]  [Epic: Tide station rollout · 1 of 7 closed]  [Start epic coordinator]
  lanes        only the epic's tickets, nested ones included; blockers outside it still named
  Sub-epics    same rows and ⋯ as Home's work table; click to drill down
  Landed       only the epic's tickets
  no tickets   "No tickets yet." instead of four empty lanes
  Esc / Home   back to the same scroll position on Home
  Graph        opens on the same epic; Home returns to the filter
```

Tickets: docket-boo.7
Design: docket-boo.7 docket-q-1cd27908d0880bce c7718d7a64d7d04c020a2a98b554d1179c614ef25daacf60c868013623ef219f B: Home filter
Visual change: docket-boo.7/busy: a busy epic's lanes with only its tickets; a blocker outside the epic is still named
Visual change: docket-boo.7/idle: an epic with nothing moving; the empty lanes say why and Blocked names the wait
Visual change: docket-boo.7/empty: an epic with no tickets says "No tickets yet."
Visual change: docket-boo.7/return: Escape or the Home link returns to the same place on Home

## Try it

After install, open Home, scroll to an epic and click it. Expand a blocker or open a sub-epic. Click Graph, then Home: you're back on the filter. Press Escape or click ‹ Home: you're back where you were on Home.

## Evidence

Captured: 897845bc03c92c1e1641c92449d2e0a975935fc4 684d7be196b4033523b460468da2d8139a0ce0cc

Both sides come from regular builds in a private Sway session at 1600 × 900, light theme, with a made-up Harbor project, a Herdr stub and a stub forge. Main has no epic filter on Home, so the before pictures show today's ticket drawer for the same epic.

| Change | Before | After |
| --- | --- | --- |
| docket-boo.7/busy | ![before](https://github.com/rpmessner/docket/blob/c8ddb84e0036d87732b324579a78d7243711d0ad/docket-boo.7/busy/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c8ddb84e0036d87732b324579a78d7243711d0ad/docket-boo.7/busy/build-after.png?raw=true) |
| docket-boo.7/idle | ![before](https://github.com/rpmessner/docket/blob/c8ddb84e0036d87732b324579a78d7243711d0ad/docket-boo.7/idle/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c8ddb84e0036d87732b324579a78d7243711d0ad/docket-boo.7/idle/build-after.png?raw=true) |
| docket-boo.7/empty | ![before](https://github.com/rpmessner/docket/blob/c8ddb84e0036d87732b324579a78d7243711d0ad/docket-boo.7/empty/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c8ddb84e0036d87732b324579a78d7243711d0ad/docket-boo.7/empty/build-after.png?raw=true) |
| docket-boo.7/return | ![before](https://github.com/rpmessner/docket/blob/c8ddb84e0036d87732b324579a78d7243711d0ad/docket-boo.7/return/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c8ddb84e0036d87732b324579a78d7243711d0ad/docket-boo.7/return/build-after.png?raw=true) |

Other states, after: Graph on the same epic ![after](https://github.com/rpmessner/docket/blob/c8ddb84e0036d87732b324579a78d7243711d0ad/docket-boo.7/extras/build-after-graph.png?raw=true), a sub-epic ![after](https://github.com/rpmessner/docket/blob/c8ddb84e0036d87732b324579a78d7243711d0ad/docket-boo.7/extras/build-after-sub-epic.png?raw=true), 780 px dark ![after](https://github.com/rpmessner/docket/blob/c8ddb84e0036d87732b324579a78d7243711d0ad/docket-boo.7/extras/build-narrow-busy.png?raw=true)

- Home input tests cover nested blockers, the shared ⋯ menu and the All projects round trip.
- In the private session, Home and Escape restored the scrolled page pixel for pixel; Graph and back restored the expanded blocker group; the fake launcher received Harbor and `--scope hbr-20` for Start epic coordinator.
- Graph still leaves out epics with no tickets, so from an empty epic it opens another diagram; switching back restores the empty filter. Graph itself is unchanged.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the final commit, and `docket check` passed.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

A filtered view of Home's existing lanes and rows; no ticket data changes. docket-boo.8 (Home on another machine's tab) and docket-8xg.5 (Triage on another machine's tab) touch nearby window code.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
