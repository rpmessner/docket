# docket-elz: Integration and verification

**Passing HEAD:** `349f7814b0bd1a06b96daa98057b58044ceb4ca8`, on integration tip `1b77418e4fa020dde62be9b24967378f99176d11`. Clean worktree. No push, PR edit, or ticket status change.

## Merge and fixes

- `d3fa564e` merged `671c40a0`, with two conflicts. In `crates/docket-window/src/graph.rs`, `Diagram::new` now receives both the live snapshot and the stage lookup. In `crates/docket-window/src/graph/diagram.rs`, the card keeps integration’s displayed state (including Stalled), and reads a stage only when that state is Building.
- `a2bdee17`, `d93c50cb`, `ba35745f`, and `fd18873c` merged `3abd2c9b`, `88e64ddc`, `c22fcdb2`, and `1b77418e` without textual conflicts.
- `f6d821e0` fixed the automatically merged clearance test’s constructor call: both optional snapshots are absent in that fixture.
- `b66a7ee3` fixed a conflict the merge did not flag: integration’s generic status renderer added a second Building label next to the inline stage. The headless window showed the duplicate and clipped the off-graph node’s ID and stage. Two window assertions failed before the fix. The inline row is now the only writer of the Building label; all other states keep integration’s status text.
- `b3a73d60` separated card construction from layout after Clippy found the merged `Diagram::new` at 103 lines. `349f7814` updated the status-vocabulary test to find the Building fallback in its inline row; the test still checks all states and the two-bar Stalled mark in rendered pixels.

## Evidence

Captured: 1b77418e4fa020dde62be9b24967378f99176d11 349f7814b0bd1a06b96daa98057b58044ceb4ca8

- `evidence/manifest.json` indexes fresh paired headless Sway captures for `graph-stages` and `epic-map` at 1198 dark and 658 light. Both sides use the same synthetic Harbor data. The final replay’s nine PNGs (including the live frame) match the evidence directory byte for byte. Replay from the build worktree using the preserved baseline binary: `bash .pi/elz/verify-r3.sh 1b77418e reuse`.
- The native window in PID `1098713` showed **Review**, then **Try it** after only the synthetic `loop.md` changed. Both labels were checked by OCR; the process did not restart. `evidence/graph-live-after-1198-dark.png` shows the updated label.
- `cargo test -p docket-window --locked input_tests::graph_stages`: 4/4. `cargo test -p docket-core --locked doc::loop_record::tests`: 9/9. `cargo test -p docket-window --locked input_tests::visual_system::status_vocabulary_graph_paints_two_pause_bars`: 1/1. Main-checkout `docket check`: valid, no errors; existing unrelated warnings.

## Review notes

- **Standards:** No open findings. The constructor and test-call issues above are fixed. The stage is snapshot data, not a new navigation or factory transition. The final gate checks lint, formatting, and tests.
- **Spec / UX:** No open findings. In both widths the stage sits in the top row, the title keeps its own row, and the off-graph mark is text, not color alone or a control. The map shows one stage breakdown; its off-graph subset stays separated by the divider when it wraps at 658. Integration’s Stalled count, legend, and non-Building labels remain. Brand and workflow reviews were not applicable; there is no new interaction. Board, List, Timeline, and stage recording are outside this ticket’s diff.
- **Risk:** No open findings. The stage reader does not change the loop format or write records. The running-window replay proves that the existing watcher reloads a loop-only edit. The visual-system test proves integration’s Stalled rendering still works. Native macOS watcher delivery was not exercised.

## Final gate

Recorded at the passing HEAD in `builds/docket-elz/gates.json`. One gate, as run in Herdr terminal `t4m2`:

```sh
cd ~/dev/utils/docket
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-elz --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' --gate-timeout 5400
```

Exit 0:

```text
check_gate docket-elz: ok
gates feat/docket-elz-stage-nodes: ok
```

Earlier runs were superseded while queued or interrupted by the reboot. The initial 30-minute gate timed out before acquiring a slot; the next completed runs caught the Clippy size limit and the outdated visual-test label. Both checks passed in the full rerun above. All gate and replay terminals have exited; no child agents or scratch windows remain.

## Try it

In the updated native window, open **Graph** for an epic with a build in review. Its node says **Review**. The same open graph changes to **Try it** when the coordinator logs the move. Open **Epic map** for the stage totals. An off-graph move contributes to both its stage and the separate off-graph count.

Native desktop only: no preview unit, URL, browser walkthrough, or video. The replay seeds temporary Git repositories and closes its own windows and compositor.
