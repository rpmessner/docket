# docket-elz: Inline stage

**Passing HEAD:** `193f844097c45382fd059db80b42068efaa79a66` on `feat/docket-elz-stage-nodes`. The cached integration tip `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc` is an ancestor. The worktree is clean. No push, PR, merge, or ticket status change.

## What changed

Building nodes show the latest factory stage inline, with `Off graph` when the last move was off graph. Nodes without a log say `Building`. The epic map shows stage counts and separates the off-graph subset with a divider, in both single-project and All projects views.

The window reads the existing loop parser in its background snapshot and watches build folders before reading their logs. The existing reload invalidates the graph. The stage writer, loop JSON, Board, List, Timeline, and the separate factory view did not change.

Commits: `bd6ab215` (feature and window tests), `3d6f54a7` (watch the linked main checkout before looking for new build folders), `193f8440` (lint fixes).

## Evidence

- `evidence/manifest.json` indexes eight headless Sway before/after PNGs for `graph-stages` and `epic-map`, both at 1198 dark and 658 light. The synthetic Harbor fixture and window size were held constant per pair. Replay: `python3 .pi/elz/capture.py before` or `python3 .pi/elz/capture.py after` in the build worktree.
- The real window in PID `2425550` rendered `Review`, then `Try it` after changing only the synthetic `loop.md`. OCR read the same node in both frames; the refreshed frame is `evidence/graph-live-after-1198-dark.png`.
- Window RED/GREEN: `cargo test -p docket-window --locked input_tests::graph_stages`. The tests first failed for the missing Review, Off graph, Building, and map labels, respectively. The final run passed 4/4, including a real file-watcher wake and the stage/subset counts in both scopes. `cargo test -p docket-core --locked doc::loop_record::tests` passed 9/9 matching parser tests.
- `docket check` in the main checkout returned `valid: true`, no errors, and existing unrelated warnings.

## Review notes

**Standards:** No open Critical or Important findings. Fixed fixture writes rejected by the lint policy and test-only ID bindings that warned during the initial gate. The final gate passed without those errors. No new workflow or state machine; the existing refresh and graph navigation stay in charge.

**Spec:** No open Critical or Important findings. The approved Inline stage rendering matches the captured node rows and map. Title rows and graph geometry are unchanged. At 658 light the subset wraps below the count text and keeps its divider; neither is clipped. Compact zoom keeps the prototype's existing cutoff for secondary labels. Factory workflow changes were outside review.

**UX:** Hierarchy, composition, typography, density, and affordance match the pick: titles stay on their own row, stage positions align, the off-graph subset stays separate, and no label looks like a new control. Stage and mark contrast against the cards measured 11.57:1 and 10.17:1 in dark, 5.70:1 and 6.52:1 in light. No brand lens (no brand guide) or flow heuristic (no new interaction).

**Risk:** No open Critical or Important findings. The watch is armed before the read, and the linked main checkout's watch is armed before checking for newly created build folders. A loop-only append woke the running window without changing tickets or restarting it (real-app proof). Existing loop parser and serialization tests pass; no new persistence or wire format. Native macOS watch delivery was not manually exercised.

## Final gate

Recorded from the main checkout in `builds/docket-elz/gates.json` at the passing HEAD above. Exact command list (one gate):

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-elz --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Final output, exit 0:

```text
check_gate docket-elz: ok
gates feat/docket-elz-stage-nodes: ok
```

The first gate failed on Clippy; the final run repeated the full gate after fixing those findings. No implementation work remains. The capture and gate terminals exited (`t45z`, `t46x`, `t46y`); no child agents or scratch windows remain.

## Try it

In the updated native window, open **Graph** on an epic with a build in review. Its node says **Review**. When the coordinator logs the move to try-it, the same open graph changes to **Try it**. Open **Epic map** to see the stage totals; an off-graph move contributes to its stage total and the separate off-graph count.

Native desktop check only: no devserve unit, URL, database, browser walkthrough JSON, or video. The headless capture script seeds only synthetic temporary Git repositories and stops its own windows and compositor.
