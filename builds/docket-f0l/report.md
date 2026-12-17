# docket-f0l — deferred notice replay

Commit `8001485fe50fd1c619c4c921be264e06e55e7bae` on `fix/docket-f0l-notice-backlog`. Clean worktree. No push, PR, ticket changes or scratch terminals.

The fan-out was in `wake/deferred.rs::Receipts::resume`, separate from initial dispatch. Each checkout now runs one background worker per replay round. It shares one Herdr snapshot, rechecks each ticket and reserves each paste separately, then reloads receipts once. `wake/round.rs` prevents overlapping rounds and uses the existing 1/2/4-second backoff before returning retries to normal refresh. No change to routing, receipt styling or store format.

## Evidence

Scratch HOME, isolated fake hc, 300 deferred decisions, live scoped fixture with repo coordinator t99, `ulimit -n 256`. The GPUI test executor normally serializes jobs. For the before probe only, temporary instrumentation ran each original replay job on a parallel thread at the spawn seam and printed errors. This was not a live desktop or Mac run. Counts are cumulative sends; `ls` includes one model refresh per load.

Before, `PROBE=1` on the window test binary filtered to `decision_backlog`:
```
Too many open files (os error 24)
ls=98 sends=26 waiting=274
ls=225 sends=85 waiting=215
assertion `left == right` failed
  left: 215
 right: 0
```
The uninstrumented serialized baseline also failed the snapshot assertion: 301 listings instead of 2. Two simultaneous refreshes started two failed rounds instead of one.

After, same fixture and limit, one production replay worker:
```
ls=2 sends=300 waiting=0
ls=1 sends=300 waiting=0
```
No error 24. The committed `decision_backlog` test sets the limit in the isolated child and checks 300 distinct sends to t99 with no extras after restart. `failed_round_backs_off` keeps all 12 waiting through two failed snapshots, blocks overlapping refreshes, then delivers 12 after the 1s and 2s timers. Focused wake suite: 161 passed. Post-commit rerun of backlog, backoff, reservation, offline decisions and uncertainty: 5 passed, 0 failed. Main checkout `docket check`: valid, no errors, existing tracker warnings.

## Review against 1f3b796e262759a8baf5c5fbc0f505fea23f9df2

### Standards
Initial gate flagged disallowed `fs::write` and `Result::ok`; fixed before commit. Replay lifecycle uses a separate exhaustive table because it belongs to the checkout, not a ready ID. No outstanding findings.

### Spec
Both tickets checked. The stored backlog drains in one replay round. Failed observations leave all records untouched; successful or uncertain pastes are not offered again. No changes to fresh dispatch or ready routing. No outstanding findings.

### Risk
The lock-protected full-record comparison still reserves a waiting record as uncertain before paste. `only_one_reader_can_reserve_a_paste ... ok`; `uncertain_is_not_retried_at_repo ... ok`. A stale timer cannot release another checkout's worker. Serial delivery trades throughput for bounded file use: a slow send delays subsequent records in that checkout. No open Critical or Important findings. Real Mac/Herdr timing was not tested per hermetic scope.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Selected output:
```
test result: ok. 637 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 122.86s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (1074 tests, 0 expectations)
Ran 10 tests in 0.259s
OK
Ran 23 tests in 0.005s
OK
```
The CLI sample question emitted its missing-evidence and missing-recommendation warnings. No build warnings. Remaining work: coordinator publication only.
