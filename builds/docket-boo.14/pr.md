## Summary

Tickets: docket-boo.14

When docket can't read another project's blocker (a locked or unreadable checkout), the dependent ticket now stays `blocked_by` and carries the lookup error. Before, docket reported it as stalled, so coordinators' Stop hooks flagged tickets that were fine.

```diff
 stalled accounting
-  waiting(blocker) -> missing decision reads as "stalled, progress unknown"
+  unreadable blocker -> blocked_by {reason: "could not read blocker", error}
+  waiting(blocker)   -> unchanged for readable blockers
```

A failed foreign-blocker lookup now keeps the dependent ticket `blocked_by` and reports the same error as `docket check`. Both ready queues already required a confirmed closed blocker, so neither selector needed a change.

In `crates/docket-core/src/repository/blockers.rs`, `Catalog::edge` records a failed read with `status: None`, `decision: None`, and the lookup error. In `crates/docket-core/src/stalled.rs`, `waiting` used to read the missing decision as a stall: `blocked by unresolved · bb-1, whose progress is unknown`. This was not a cleared dependency in the ready selectors. It was a false stall that also put the dependent into `go_outside_queue`. The accounting pass now handles a failed lookup before `waiting` interprets blocker progress. No retries, timeout changes, or changes to foreign project discovery.

`stalled --json` emits this `accounted` object for the held-lock case, with scratch paths redacted:

```json
{
  "kind": "blocked_by",
  "ticket": "bb-1",
  "reason": "could not read blocker bb-1",
  "error": "unreadable repo <scratch>/beta for blocker bb-1: <scratch>/beta/.git: operation would block"
}
```

Successful blocker reads do not emit the new optional `error` field. There is no new `accounted.kind` or `pickup` value, so the v1 consumer contract stays unchanged. `~/.claude/hooks/stalled-go.py` selects only `kind == "stalled"`. The current `~/dev/utils/skills/skills/dispatch/scripts/go-state.py` reads `go_outside_queue` from Docket, which excludes the open dependent. Its legacy fallback already skips `blocked_by`. Neither reader needs an update.

## Try it

No preview or recording is needed. In `~/dev/utils/docket-worktrees/docket-boo.14-foreign-lookup`, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test foreign`. Expect `foreign_blocker_lifecycle ... ok`. The test creates its own two checkouts and does not change your tickets.

## Evidence

- **Red:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test foreign` exited 101 on the unchanged production code. The fixture's unreadable foreign ticket produced `kind: stalled` instead of `blocked_by` after both ready queues returned `[]` and `check` reported the read error. Log: `/var/tmp/docket-boo.14-foreign-lookup/red.log`.
- **Green:** The same test passed on the final code. An open blocker keeps `blocked_by` without an error. An unreadable blocker carries the `check` error, stays out of both ready queues, and stays out of `go_outside_queue`. Closing the blocker admits the dependent to both ready queues. `cargo test -p docket-core --locked --test stalled` also passed all 10 tests, including the existing Backlog and cycle behavior.
- **Held lock:** `python3 /var/tmp/docket-boo.14-foreign-lookup/locked.py` ran against the built CLI from the worktree. An exclusive lock on the scratch foreign checkout's Git common directory produced the `operation would block` result above. Both ready queues stayed empty; releasing the lock and closing the blocker restored readiness.
- `docket check` in the main checkout reported zero errors. Existing ticket warnings remain.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

One optional `error` field on `blocked_by` entries; no new kind or pickup, and the consumer contract is unchanged. The ready queues already required a confirmed closed blocker.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
