# docket-dgp — merged notices after quick close-out

Fix `1c553ba7f8755e7b9695be126c8d9773e80924ab`; merged integration tip `035129c` at `0cbea837c6cce85e5a5209751ae75c02726df2ee`. Clean worktree on `fix/docket-dgp-merged-notice`.

The window remembers the unique matching ticket holder per PR URL from the last successful open listing. A confirmed merge consults that snapshot only when no current hold links to the URL. It still compares the holder to the approval recipient. No new files on disk or changes to notice wording.

## Evidence

On ae1aa94 with the regression test, `held_merge` recorded `send --json --if working t99 [docket] alpha #7 is merged.` once instead of zero after release and closure. To repeat: `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 cargo test -p docket-window --locked -- held_merge approved_merge watched_merge input_tests::wake::pulls`. All four passed with the fix, including both merge/release orders and expiration after another open listing without a hold.

## Standards

Reviewed ae1aa94...1c553ba. Fixed Clippy findings on reader length, test item placement and dropped errors. Snapshot data follows the existing refresh machine and resets on retarget. No open findings.

## Spec

Matching holder gets the approval but no duplicate merge wake. A different holder, unrelated URL, no hold, watched PR and closure without merge keep existing behavior. No open findings.

## Risk

Level 4: `held_merge ... ok`, `approved_merge ... ok`, `pulls ... ok`, `watched_merge_stays_with_the_approval_recipient ... ok`. The old snapshot is consulted before replacement; a current conflicting link prevents fallback. No persistence, API, wire or config changes. `pulls.rs:284` still uses the holder as a proxy, not proof of who merged: an outside merge between reads can be silent for that holder. Nonempty local listings now load the checkout in the background. No Critical or Important issues outstanding.

## Not verified

No live GitHub, Herdr delivery, restart or performance test. Scratch stores and fake commands only; no terminals or windows started. No implementation work remaining; publication belongs to the coordinator.

## Final gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0 after merging 035129c. `/tmp/dgp-integrated.log`: 974 Rust passes across invocations, 0 failed (589 window); `text guard ok (982 tests, 0 expectations)`; Python 10 OK + 3 OK. CLI fixture warnings: missing evidence and recommendation. Main-checkout `docket check`: valid, no errors, unrelated ticket warnings.
