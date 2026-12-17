# docket-21m — round 2

Commit `5b50466b` on `feat/docket-21m-far-layout`, following `7cd59ed0` and `86a55a3b`. Clean worktree. No push. Integration has advanced by 29 commits; rerun the gate after integration.

## Summary

Far Board now builds Local’s epic overview from snapshot rows, with the same filters, grouping, ordering and four count columns. One or two epics still open in lanes. Select an epic to see its lanes and return to the overview. The shared footer shows project coordinator, Focus, stalled count when present, running count and build limit. Focus still targets the terminal, but the label names the project. Disabled controls explain themselves on hover. The machine notice, freshness and Refresh occupy one row.

## Evidence

`evidence/manifest.json` preserves the original before files and points to 44 new `after-r2/` captures. Verified all 22 triples at 658×1200 or 1198×1200 and byte-compared the new files with `.pi/r2-evidence/`. Headless GPUI Request::Shot, disposable projects and stubbed Herdr only.

UX composition review across both widths: the overview and footer now anchor the same positions relative to their frames. ImageMagick found zero differing pixels in the bottom 50 px at both widths and in Board crops 640×600+10+150 and 760×600+10+62 respectively after allowing 32 px for the far notice. The wide decisions comparisons initially showed Local lanes because the fixture navigated before drawing Home; corrected and asserted the overview. Narrow decisions repeated the machine name beside the notice; replaced that repetition with the freshness chip. Graph and reader remain visibly different (below).

## Remaining differences from Local

- Selected machine, scope notice, freshness, Refresh/Retry and named receipts identify where actions go. Failure states can show extra diagnostic text. The picker, history and page selection belong to each machine. A watched project without ticket data has no ticket pane. Work and steps require a specific project.
- Inbox and Answered have no remote feeds. Pull approval stays disabled, send-back depends on advertised capability. No new remote writes, chat launch, wake, undo or checkout menus. The example pull and receipt are far-only, so badges and approval groups differ. Empty-state copy reflects the source.
- The snapshot supplies tickets, not a checkout or graph canvas. Graph uses dependency columns without interactive map, paging, zoom or batch actions. List uses compact rows and effective idle days. Snapshot search remains in supported finders. Reader shows remote text, document links and Back to list instead of local file actions and bookends. Timeline uses shared triage where available and snapshot fallback otherwise. Backlog actions and build controls depend on the remote data and capabilities.

## Review notes

Spec: exercised both widths, group order, filtering, drill-down, return, coordinator name and footer placement. Counts include confirmed slot waits. Standards: reused overview and footer renderers; kept session navigation and remote action routing separate. No live SSH, GitHub, real second machine or hardware-rendering check. No new scratch terminals or windows. Prior scratch t2cq exited.

## Verification

19 focused machine tests passed. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 (`.pi/r2-full-gate.log`): 603 window tests passed, 0 failed; Python suites 10 and 20 OK. `git diff --check` clean; main-checkout `docket check` valid, no errors.

## Try it

From the build worktree:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_LAYOUT_SHOTS="$shots" cargo test --locked -p docket-window --lib studio_layout
```

Compare `local-board-1198.png` and `far-board-1198.png` in `$shots`, then the 658 pair. Expect six matching epic rows and the same Coordinator: docket footer; far has one extra notice row. Native GPUI, not a web preview: no preview unit, database, walkthrough or video.
