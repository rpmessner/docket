# docket-b1a — finished epics

Branch `feat/docket-b1a-finished-epics`, HEAD `f3469d4`. Commits: `4b8b9ba` core and CLI, `ca40ef9` owner action and progress, `b6956b7` merge of integration `4cd4dfc`, `d3de35e` docs, `f3469d4` navigation fix. No push or PR. The two pre-existing untracked ticket files are untouched. Ticket claimed in main; close-out belongs to the coordinator.

An open epic with children waits for closure when all descendants are closed. Board, Graph and Go show Finished, a direct child count and Close epic. Confirmation rechecks the tree under the write lock. Undo never restores revoked Go: an epic without inherited approval reopens in Backlog. Board fill tracks the done fraction. Main-checkout check warns; close prints the notice to stderr after a successful last-child write. Updated README, spec and coordinator close-out.

## Evidence

- Before: `/tmp/docket-b1a/baseline/`; after: `/tmp/docket-b1a/accepted/`. Copy these to pr-assets. Each has 12 GPUI captures of made-up data: `{658,1198}-{Board,Graph,Go}.png` and `{658,1198}-board-{0,1,2}.png` for the lane views. Reviewed both widths. No desktop captures, scratch windows or terminals. Checked Hyprland: no b1a runtime.
- Core table failed on the finished sub-epic before implementation. CLI test failed on missing final-child notice. Rendered test initially missed the action on all six surfaces. All now pass. Tests measure 0/80/160 px filled out of 160, exercise confirm and cancel, close and Undo across a reload, and refuse closure when new work arrives during confirmation.
- Main `docket check`: valid, no errors. Integration already closed Navigation. No real ticket used as test data.

## Review against 9d4d3e0e4c5545cfc102b95350955d682f2bbca2

- Standards: reused triage FSM and receipts. Fixed function length and typed JSON lint findings. No protected config or suppression changes.
- Spec: fixed finished sub-epics appearing in Ready/Go counts, and a tile-center collision with Close epic. First gate failed `board_finished_and_unassigned` and `epic_links`; moved action to the right and kept View all reachable. Both and `scrolled_epic_links` passed on rerun. No open important findings.
- Risk: no stored status, wire or ticket JSON change. New core Triage variant is not in CLI action allowlist. Verified stale-child refusal, approval revocation, Undo and JSON output. No open critical findings. Remote UI and vocabulary changes are outside the ticket.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full output: `/tmp/docket-b1a/final-gate.log`. Rust test result lines: 491 passed, 0 failed, 0 ignored. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (493 tests, 0 expectations)
Ran 10 tests in 0.264s
OK
```

## Try it

From this worktree, run:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_FINISHED_SHOTS="$shots" cargo test --locked -p docket-window --lib finished_epic
printf 'Captures: %s\n' "$shots"
```

Open `658-board-0.png`, `658-board-1.png` and `658-board-2.png` for empty, half and full bars. Compare `1198-Go.png` with `1198-Graph.png`: Release the atlas says Finished · 2 closed and offers Close epic. The tests seed temporary Git repositories and exercise the owner clicks headlessly. No browser preview, unit, URL, database, walkthrough or video applies to this native GPUI build.

Remaining: coordinator review, evidence publication and ticket close-out. No build work outstanding.

## Round 2

Merged requested integration tip `c4f2702` into `f3469d4` as `5f66dce`. Resolved README, Go view and spec conflicts. Go now orders New, needs your decision → Finished epics → Ready → Stalled → Not ready yet → Approved. New and legacy unmarked rows count toward badges, not finished epics. No persistence or wire changes in this resolution.

The mixed fixture caught a deferred new epic with only closed children grouped as Finished on the map. Fixed that in the shared Board/Graph summary. At both widths the test verifies separate New and Finished actions, order before Ready, and a badge of 2 for one new decision and one legacy ready ticket, excluding the finished epic. Undo of a direct-Go epic returns to decided Backlog, not New.

Use `/tmp/docket-b1a/round2/` instead of `accepted/` for after captures. Reviewed 14 PNGs, including `658-mixed-Go.png` and `1198-mixed-Go.png`. The Try it command above regenerates them. No scratch windows or terminals remain.

Eight focused rendered tests passed. The one round 2 gate exited 0: 495 Rust passes across result lines, no failures or ignores, cargo-deny and lint floor OK, text guard 497 tests / 0 expectations, 10 Python tests OK. Full log: `/tmp/docket-b1a/round2-gate.log`. Main `docket check` valid, no errors. Linked commit hook reported eight Backlog/Go warnings; no marks changed. Worktree clean.

Integration advanced again to `ef44121` (docket-fow) after the requested merge. `git merge-tree` reports a clean merge with that tip; it is not included in the tested commit. No push or PR.
