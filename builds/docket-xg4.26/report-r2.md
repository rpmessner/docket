# docket-xg4.26: Caption strip

Large epic graphs open at 65%, centered on Building and Blocked tickets. If there are none, the camera uses Ready tickets, then the first column. When the attention box is larger than the pane, the camera shows its top-left. Small graphs still open fitted.

The first row holds Epic map, the epic title, and the pager. The second holds the status counts, zoom readout, and Fit. Below 65%, nodes show their ID and existing status mark, with a bottom rule and lighter edges. The graph layout, pager actions, split width, and 25–300% zoom range are unchanged.

## Evidence

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 9a0b77ff08f5a1b2bac0b6f1b031093bc351fdcb

`builds/docket-xg4.26/evidence/compare/<change>/{before,after}.png`, in approved order:

| Change | Before | After |
| --- | --- | --- |
| `open-658` | 39% fitted | 65% centered on all four attention tickets |
| `open-1198` | 47% fitted | 65% centered on all four attention tickets |
| `fit-658` | 39% | 39%, all 40 IDs |
| `fit-1198` | 47% | 47%, all 40 IDs |
| `small-658`, `small-1198` | 100% | 100%, both ID and title visible |

Private headless Sway, 1× scale, fictional Harbor fixture. Each opening Graph pane matches the approved Caption strip pixel for pixel. The Fit panes differ in fewer than 0.05% of pixels, with lighter edges. The new Pairing control outside the Graph is already present in the integration tip. The narrow capture keeps the approved peripheral crop. The counts and controls stay together (law of proximity). The compact counts still rely on the legend or tooltip, and the bottom rule is a quieter click cue than an outline. Both are part of the picked design. The fitted ID ink and card fill measure 10.17:1 in the dark capture. Other appearances were not compared to the pick.

Red: `cargo test --locked -p docket-window input_tests::graph_fit -- --nocapture` failed on the integration tip with a 39% opening, a clipped title, and no Fit button. Green: `cargo test --locked -p docket-window graph` passed all 55 focused tests. The rendered tests measure every attention ID box at 10 px or taller and in view, click Fit at both widths, check all 40 cards, check the 100% small epic, and cover zooming back below the floor. The native screenshots use `docket ui send reset`, which invokes the same action as Fit. The private compositor did not deliver the attempted simulated pointer click; pointer coverage comes from the rendered GPUI tests.

## Review

- **Standards: ready.** `Framing` separates opening, explicit Fit, and manual projection without a flag that can contradict the camera. These are rendering data, not new input acceptance states. No lint exceptions. Attention bounds are computed when the diagram is built, not on every paint. Focused Clippy and the full gate pass.
- **Spec: ready.** The existing narrow pager geometry test caught the menu opening off the right edge after the pager moved. It now anchors to the right edge without changing pager actions or jump behavior. Rendered tests cover opening and Fit at both widths. Unit tests cover the Ready and first-column fallbacks and oversized attention.
- **Risk: ready.** History and blocker links store the in-memory framing choice, so going back does not turn Fit into a 65% opening. The rendered Back test restores the fitted zoom and pan. The first full gate found a wire test that hardcoded 35% after one zoom step on an unmeasured viewport. The test now checks the 10-point step and still requires the same reader, ticket, and epic. It passes both targeted and in the final gate. `ui send reset` still fits the whole map within the existing range. No wire format or stored settings changed.

## Open list

- #440 (`docket-xg4.24`) is not included. It overlaps `graph.rs`, `graph/breadcrumb.rs`, `graph/diagram.rs`, and `graph/tests.rs`. When it lands, reconcile the new display states and marks with attention ranking, compact counts, and the fitted mark. This build keeps the current vocabulary and symbols.
- No column snapping, tooltip copy change, or new mark treatment. Fit still stops at the existing 25% minimum, so an epic larger than the viewport at that scale still needs panning.
- No further build work is open. The branch is clean. No child agents, browser preview, or scratch window remains. Build terminals `t3p1`, `t3p5`, `t3p7`, `t3pf`, `t3ph`, `t3pm`, `t3pn`, `t3pq`, `t3pv`, `t3pw`, and `t3qs` have exited.

## Try it

Run `python3 ~/dev/utils/graphbig/.pi/try-graph-fit.py` from a Wayland terminal. The script seeds the fictional Harbor repo and opens it with separate config, state, and runtime directories. The launch was verified under private Wayland at 65%.

1. Check the full title and the two Building/Blocked pairs in the center.
2. Click **Fit**. Look for all 40 ticket IDs and the lighter edges.
3. Click **Next epic**. The single-ticket graph opens at 100%. Close the window to remove the scratch repo.

Browser preview unit, owner, URL, database, walkthrough JSON, and browser recording: not applicable to the native window. The brief specifies no browser checks.

## Commits and final gate

- `f5e62a69b206f8adf78ae151b3057c2c3dc2dc3f` Open large epic graphs at readable zoom.
- `9a0b77ff08f5a1b2bac0b6f1b031093bc351fdcb` Check the Graph zoom step over the wire.

The integration tip was confirmed unchanged and is an ancestor of the branch. From `~/dev/utils/docket`, the single recorded gate ran in `~/dev/utils/graphbig`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.26 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-xg4.26: ok
gates feat/docket-xg4.26-graph-large-epics: ok
```

Exit 0. `builds/docket-xg4.26/gates.json` records the command and passing HEAD `9a0b77ff08f5a1b2bac0b6f1b031093bc351fdcb`. Offline `docket check` returned `valid: true` with no errors. `git diff --check 9d4c274f...HEAD` passed.
