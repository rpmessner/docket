# docket-dnc.37.15 — round 2

History is one stack for the whole window across repos, not one per checkout.

Merged `feat/docket-dnc.37.3-split-desk` at `4add94e` into `feat/docket-dnc.37.15-history` as `db994ef` (parents `9a8a650`, `4add94e`). The only conflict was Go's Panel: retained scroll access for history and removed `show_hidden` with Not now. Go wake retry receipts are intact. Worktree clean; no push or PR.

Backlog now records visits, restores through ShowBacklog, and tracks its own scroll. History skips Backlog reader entries once the ticket is no longer deferred. Go readers over a Backlog finder remain distinct. The existing reason editor already consumes Alt+Left before the root history listener; no duplicate key handler needed.

Both new rendered tests failed before the integration fixes and passed after. `back_and_forward_across_backlog` covers Board → Backlog → Timeline in both directions. `backlog_history_never_parks_or_brings_back` uses scratch data and recording hc: typing `Wat`, Alt+Left, `i` saves `Wait`; Back from a ticket returns to Backlog; stale readers are skipped after Bring back. Ticket bytes and recorded sends stay unchanged during traversal.

## Try it

In a scratch repo, park a Go ticket with the reason above. Open Backlog, open that ticket and press Back, then Forward. Close it and choose Bring back. Back should skip the stale reader and leave the ticket active.

## Verification

`scripts/gate.sh` exited 0, including 180 window tests, 0 failures. `git diff --cached --check` passed before commit. `docket check` valid with a warning about a stale Go mark on closed `docket-b1n`; left it untouched. No live desktop or hardware probe repeated in round 2.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (310 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.273s

OK
```
