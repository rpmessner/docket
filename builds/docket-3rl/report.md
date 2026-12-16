## What changed

The window now uses core’s `PullCheck::result` and `failure` instead of a second classifier. A nonempty conclusion wins even when status lags. Otherwise commit statuses use `state` and unfinished runs stay pending.

`forge::open_pulls` requests the rollup. The window uses it for rows, details, Send back and advisory notices; `question/delivery.rs` only formats the notice. Remote snapshots feed machine cards and the remote Send back recheck. `docket pull show` and the merge guard check head-specific approval, not CI. No approval, advisory or Send back policy changed.

## Evidence

On 6b84d25, `cargo test -p docket-window --locked rollup_uses_the_conclusion` returned Pending instead of Mergeable with one IN_PROGRESS/SUCCESS and ten completed successes. `cargo test -p docket-core --locked --lib remote_check_uses_the_conclusion` returned None instead of SUCCESS. Both now pass, including FAILURE, NEUTRAL, SKIPPED, null and empty conclusions for running/queued checks, and state-only commit statuses. gh 2.106.0’s `api/queries_pr.go` uses a non-pointer string for conclusion (unset exports as `""`).

Commits bf91f1f, 76cae4f; merged ae1aa94 at 06a6da6. Worktree clean. No scratch terminals.

## Review notes

- Standards: fixed the initial Clippy rejection of the test’s JSON map by parsing JSON directly. No open findings.
- Spec: no gaps. The observed row is ready for review; failed and genuinely unfinished checks remain distinct.
- Risk: no wire, persistence, config or API shape changes. `advisory_rollup` and `pane_pulls::advisory::advisory_checks` passed, confirming advisory failures remain nonblocking. No open findings.

## Final gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0 after the merge. Rust: 974 passed, 0 failed, 0 ignored. `advisories ok, bans ok, licenses ok, sources ok`. Python: 10 and 3 tests OK. `docket check` valid, no errors; unrelated ticket warnings.

Not verified: live GitHub and the owner’s window; used synthetic fixtures. No remaining build work. Publication belongs to the coordinator.
