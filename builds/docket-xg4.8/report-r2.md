# Report: docket-xg4.8 (Graph toolbar: status counts)

Partial on one point: the coordinator's integration tip moved seven times during the run (a354ddea, fe504ca8, cd47da01, b092a32d, 453743d6, each merged). The final gate and focused gates pass on the current branch HEAD `58efbac3`, which merges integration tip `453743d6`. If the tip moves again, the gate needs a re-run at the new HEAD.

## Summary
- Graph toolbar shows icon plus count for all four statuses in Board, List and legend order: Blocked, Ready, Building, Done.
- Zero counts and Done are muted plain text; tinted pills only above zero.
- Below 900px (both pictured views): bare counts, e.g. `⊘ 2  ○ 1  ◔ 0  • 2`.
- At 900px and wider (coordinator answer on the question, option a): words kept, Done added as muted `Done (n)`.
- The epic jump menu rows use the same `counts()` function and get the same compact form plus Done (coordinator approved).
- Ready uses the shared ring mark (`state_mark_sized`), the same as List.

## What changed
- `crates/docket-window/src/graph/breadcrumb.rs`: `counts()` iterates Blocked, Ready, Building, Done. A chip is tinted (`t.pill`) only when count > 0 and state is open; otherwise muted text and muted mark. Each chip has `Graph count <Status>` as a test target. Compact (`< 900`) shows the bare count; wider shows `<Status> (n)`. Tooltip and aria label unchanged in shape.
- `crates/docket-window/src/input_tests/board_lanes/breadcrumb.rs`:
  - `graph_counts_follow_board_order_with_done` (window seam test at 658 and 1198): the four chips are left to right in Board order and stay inside `Graph counts`.
  - `graph_toolbar_capture`: env-gated (`DOCKET_TOOLBAR_SHOTS`, `DOCKET_TOOLBAR_PREFIX`) whole-window `Request::Shot` writer. Same pattern as the existing `graph_capture`; it is a no-op without the env vars.
- Commits on the branch:
  - `e4c9fbfc` feat(docket-xg4.8): Graph toolbar counts for all four statuses (the feature, order test and capture harness).
  - Merges of integration tips (no conflicts): `28ab6db9`, `8b334e4a`, `00b2c552`, `e579b970`, `58efbac3`.
- Not pushed, no PR, no merge. Ticket status untouched.

## Evidence
Real whole-window `Request::Shot` captures, scale 1, `capture_motion` pinned off, made-up data (epic `docket-q4a`: 3 Blocked, 1 Ready, 0 Building, 1 Done). Before is the integration tip with `counts()` restored from the tip (`git show <tip>:…/breadcrumb.rs`), after is HEAD. Both sides come from the same test run against the same tip.

Pictured views (in `builds/docket-xg4.8/evidence/`, listed in `manifest.json`):

| change | before | after |
|---|---|---|
| docket-xg4.8/graph-1198-split-dark | before-graph-1198-split-dark.png | after-graph-1198-split-dark.png |
| docket-xg4.8/graph-1198-split-light | before-graph-1198-split-light.png | after-graph-1198-split-light.png |
| docket-xg4.8/graph-658-dark | before-graph-658-dark.png | after-graph-658-dark.png |
| docket-xg4.8/graph-658-light | before-graph-658-light.png | after-graph-658-light.png |

Caveat: the approved pictures were made from a different fixture (epic `docket-k6f`). These are not pixel-identical to them; they show the same layout and treatment on different data.

### Not pictured, follows the pick
Under `evidence/not-pictured/` (not in the manifest, per coordinator):
- `graph-1400-dark`: wide Graph toolbar, dark. Before/after.
- `jump-menu-1400-dark`: epic jump menu open over the same Graph. Before/after.

## Review findings
- **Standards**: `cargo fmt --all --check` clean (formatted the two touched files). `cargo clippy -p docket-window --lib --tests` with `CARGO_BUILD_WARNINGS=deny`: zero warnings. Lint floor and text guard pass.
- **Spec**: pictured compact form matches the approved All-four picture in structure: icon+bare count, pills only above zero, zero and Done muted, same order. Counts are not pixel-identical to the pictures (fixture differs).
- **Risk**: no persistence, wire, or public API change. The jump menu row change is the coordinator-approved shared-function effect. The capture harness is env-gated test code only.
- **Fixed during build**: fmt complaint on the two touched files (formatting only).
- **Open**: none found in the code.
- **Unverified**: I visually checked graph-1198-split-dark, graph-658-light and graph-1400-dark after captures. I did not individually inspect graph-1198-split-light and graph-658-dark after captures (they came from the same run; I did not zoom into them). No greyscale check was run. No ux-critique pass against the approved pictures at pixel level.

## Gates
Final gate, from the main checkout under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600`, at HEAD `58efbac3`:

```
flock … timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.8 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
check_gate docket-xg4.8: ok
gates feat/docket-xg4.8-graph-toolbar: ok
```

Earlier attempt at HEAD `8b334e4a` failed only at `cargo deny`: GitHub returned 503 while fetching the RustSec advisory database (`gate-fail-1.log`, kept in the build folder). The retry passed and the gate was re-run on each later tip.

Focused gates recorded at HEAD `58efbac3` (`closeout.py gate docket-xg4.8`):
- `/usr/sbin/mise exec -- cargo fmt --all --check`: ok
- `python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml`: ok
- `scripts/guard-text.sh`: ok
- `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo clippy -p docket-window --lib --tests --locked`: ok
- `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib input_tests::board_lanes::breadcrumb`: ok

Also: `input_tests::board_lanes` (17 tests) passed on the earlier tip before the merges.

## Remaining work
- Re-run the final gate and focused gates if the integration tip moves again (it has moved after each of the last several merges).
- Walkthrough JSON and recording were not done: the brief says Browser checks: None, so I did not start a devserve preview.

## Try it
No preview started (brief: Browser checks None). Nothing to try except by building: `DOCKET_TOOLBAR_SHOTS=<dir> DOCKET_TOOLBAR_PREFIX=after cargo test -p docket-window --lib graph_toolbar_capture` writes the four pictured views plus the not-pictured pair.

## Test sessions
None started. No `hc kill` needed.

## Design-round report
The round's report was preserved as `builds/docket-xg4.8/report-design-round.md`.
