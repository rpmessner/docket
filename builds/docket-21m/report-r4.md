# docket-21m — final integration

Captured: d7c6b386308adeddba84171f0abcfee881e17b7f 41f3776f93a2c232b9716adb5eac1626da056b93

## Summary

Merged the final split-desk tip into `feat/docket-21m-far-layout`. Resolved Board, Graph and overview conflicts by retaining Local coverage badges and links alongside machine-specific routing. Preserved Local’s initiative footer sizing and kept local launch notices off remote sessions. No push.

## Evidence

`evidence/manifest.json` retains the coordinator’s eight rows and filenames. Replaced and byte-verified all 24 referenced PNGs: before, after and one Local `extra` per row. Board, List, Graph, reader, Questions, Pull requests and Work approvals at 1198×1200; limits at 658×1200. `manifest-all.json` unchanged (SHA-256 `899e9e5298c6a1d8f89fe61343b01889157e4fcedef53ad22f6f26b06d1511a1`).

GPUI Request::Shot on disposable archives of the two commits, with test-only fixture additions on base and capture selection limited to those eight cases. Cargo reused the base binary on the first head attempt; discarded that output and forced recompilation of all head crates. Confirmed 8 base and 16 head captures, including the Local references. Logs: `.pi/r4-base.log`, `.pi/r4-head.log`.

## Review notes and remaining differences

The wide pairs retain the same split, overview counts and bottom bar. The narrow limits controls remain above the footer. Far includes one machine notice and freshness row. Remote sessions keep their own navigation and use snapshot data, not Local checkout coverage or initiative controls. Graph is dependency columns, List is compact, and the reader uses remote links. Inbox, Answered and pull approval stay disabled; actions and counts reflect advertised capabilities and available data. Synthetic pull and receipt data differ from Local. No live SSH, GitHub, hardware or second-machine checks. No new scratch terminals or windows.

## Verification

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the committed tree (`.pi/r4-gate.log`): 631 window tests passed, text guard 1065 tests and 0 expectations, Python suites 10 and 23 OK. Rebuilt the unfiltered worktree test harness after captures; 19 machine tests passed. `git diff --check d7c6b386 HEAD` clean, main-checkout `docket check` valid, worktree clean.

## Try it

Open `evidence/after-far-board-1198.png` beside `evidence/local-far-board-1198.png`. Expect six epic rows and matching coordinator footers, with the extra scope row on far. Compare the limits pair at 658 for the compact layout. Native window, no web preview or database.
