# docket-4kb.8 · Button in the ticket

Commit 86acdc01e7eb88d5915dc6c3d86135b0598e2546 on feat/docket-4kb.8-backlog-button. Clean worktree. Integration ref origin/feat/docket-dnc.37.3-split-desk already merged at 7f8413e5b1b02374f39e535c524f86781cb5ea55. No push, PR, child terminals or desktop windows.

Move to Backlog now sits beside Approval in the reader, using the Work approvals compact button. Removed the duplicate menu item. The remaining choices, eligibility checks, optional reason, receipts and Undo use the existing paths. No change to Board cards or core.

## Evidence

Captured: 7f8413e5b1b02374f39e535c524f86781cb5ea55 86acdc01e7eb88d5915dc6c3d86135b0598e2546

Whole-window GPUI captures at 1× with the same synthetic timetable data, under `/home/rpmessner/dev/utils/docket/builds/docket-4kb.8/evidence/`. Before used base product code with the capture test added; after reran from committed HEAD. ImageMagick compare -metric AE against each picked PNG:

- `reader-658/{before,after}.png` — 658×900, button beside Approval. Zero difference from pick.
- `reader-1198/{before,after}.png` — 1198×900, same button in split. Zero difference from pick.
- `row-658/{before,after}.png` — 658×700, Board. Zero difference from pick or before.

UX critique: affordance (clickability, status, words, discoverability) and composition (balance, spacing, rhythm, grouping) pass in these captures. The new action is visible without hover or a menu. No brand docs found. Heuristic review: recognition improved; user control has one existing limitation below. No other findings for this action.

## Standards

Reviewed `git diff 7f8413e...HEAD` (five docket-window files) against AGENTS.md and the house baseline. Fixed a Clippy semicolon warning. Existing actions and state machines handle the operation; no extra state, lint exceptions or protected changes. No open findings. Nothing declined.

## Spec

The original headless assertion failed at `s.visible("Move to Backlog")` with Approval closed. `input_tests/reader_park.rs:74` now exercises all five routes × own, inherited and undecided, using children so even Graph has all three. Pointer clicks persist parking; Undo restores both approval forms. Undecided work retains optional reason and offers Undo. Keyboard activation, live/unknown build locks, closed and already parked cases covered. Fixed long titles exceeding the original 90px scroll area and the menu crossing the footer at 480px height. At 900px the title can wrap up to 210px before scrolling; below 600px window height the original 90px scroll cap remains. Actions wrap below status, then stack at the minimum split. `reader_header_wraps` measures 120/160 characters and docket-dnc.37.17 at minimum split, 658 and 1198. No open implementation findings. Declined: changing where Graph lists standalone tickets, outside this reader change.

## Risk

Safety fact: `go/reader.rs:46` rechecks the rendered ticket ID, current screen, status, choice and build state before dispatch. No new persistence, wire, API, shared config or concurrency logic. Level 4 proof: focused GPUI tests with repository reloads, `25 passed; 0 failed`. Cheapest recheck: `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --locked --lib -- reader_park:: approved_work:: go_wording_on_graph_and_reader`.

Existing limitation, not changed: in the legacy unmarked fixture, clicking Undo after parking left the ticket parked. `docket-core/src/repository/write/triage.rs:102` refuses Undo that would restore work without Go. The tests check the offer, not successful reversal for this case. Heuristic severity 2, recovery: consider explaining the refusal before the owner tries Undo in a separate ticket. Declined: changing that policy. No new open risks. Verdict: ready; no open Critical or Important findings across the three axes.

## Verification

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0. Full log `/tmp/kb8-gate.log`. Window 473 passed, 0 failed. CLI fixture emitted missing evidence/recommendation warnings. Cargo deny: advisories ok, bans ok, licenses ok, sources ok. Lint floor ok (68 entries, 6 crates). Platform boundary OK. Text guard ok (823 tests, 0 expectations). Python: Ran 10 tests, OK. Main checkout `docket check`: valid, no errors; unrelated claimed/nothing-running warnings. Commit hook also reported unrelated ticket warnings for docket-akf and docket-e7x.

## Try it

After the coordinator installs this revision, open a disposable approved ticket from Board or List. Look immediately left of Approval (below status in a very narrow split). Click Move to Backlog without opening the menu. Expect Backlog and Undo. Click Undo and expect Approved again. Open Approval: Remove Go remains; Move to Backlog isn't duplicated.

For an isolated preview from this worktree, use a new empty output directory: `shots=$(mktemp -d); DOCKET_PARK_SHOTS="$shots" CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --locked --lib reader_park_captures; ls "$shots"`. The test seeds its own temporary Git repository and writes three PNGs. Native GPUI, no browser checks: no preview unit/URL, database, walkthrough JSON or video applies.

## Not verified

No live owner-window interaction, installation or real-ticket parking. Owner trial and publication remain with the coordinator. No ticket close.
