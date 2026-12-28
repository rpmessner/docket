# docket-boo.14 build report

## What changed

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

## Evidence

- **Red:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test foreign` exited 101 on the unchanged production code. The fixture's unreadable foreign ticket produced `kind: stalled` instead of `blocked_by` after both ready queues returned `[]` and `check` reported the read error. Log: `/var/tmp/docket-boo.14-foreign-lookup/red.log`.
- **Green:** The same test passed on the final code. An open blocker keeps `blocked_by` without an error. An unreadable blocker carries the `check` error, stays out of both ready queues, and stays out of `go_outside_queue`. Closing the blocker admits the dependent to both ready queues. `cargo test -p docket-core --locked --test stalled` also passed all 10 tests, including the existing Backlog and cycle behavior.
- **Held lock:** `python3 /var/tmp/docket-boo.14-foreign-lookup/locked.py` ran against the built CLI from the worktree. An exclusive lock on the scratch foreign checkout's Git common directory produced the `operation would block` result above. Both ready queues stayed empty; releasing the lock and closing the blocker restored readiness.
- `docket check` in the main checkout reported zero errors. Existing ticket warnings remain.

## Recorded gate

Command run from `~/dev/utils/docket` after the final commit:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-boo.14 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The only recorded gate command was `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. It exited 0 at `e170e4793fd73ca84e45af2a21c133d02fd37ae1`. Final output: `gates fix/docket-boo.14-foreign-lookup: ok`. The receipt at `~/dev/utils/docket/builds/docket-boo.14/gates.json` records format, Clippy, no-desktop build, workspace tests, cargo-deny, lint floor, text guard, script tests, and Mac script tests. The first gate failed the Clippy function-length limit; the follow-up commit fixes it. The receipt pins the branch head, not a merge with the current integration tip.

Commits:
- `7aa913f4c92dce7edba187a20029d953c6cc52f1` keeps the dependent blocked and adds the CLI regression.
- `e170e4793fd73ca84e45af2a21c133d02fd37ae1` extracts the unreadable-blocker case and shares the CLI assertions to pass Clippy.

## Try it

No preview or recording is needed. In `~/dev/utils/docket-worktrees/docket-boo.14-foreign-lookup`, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test foreign`. Expect `foreign_blocker_lifecycle ... ok`. The test creates its own two checkouts and does not change your tickets.

## Review notes

Reviewed the final diff against `44abba5bde0587149783dcddf11e50bf8b1cd94c`, in order:

- **Standards:** Fixed the Clippy length finding by separating unreadable lookup accounting from `waiting`. The final gate passed without lint suppressions. No open findings.
- **Spec:** The CLI test covers unreadable, open, and closed blockers. The held-lock probe covers the timeout. Successful Backlog and cycle reporting remains intact. No open findings.
- **Risk:** The real CLI proves the existing kind is preserved, a lookup error does not admit the dependent to either queue, and a successful close still clears it. Both downstream Python readers were inspected but not run as live Stop hooks. No changes to persistence, locks, or timeouts. No open findings.

No implementation work remains. Publication and merge verification belong to the coordinator. Herdr terminals `t1038`, `t1039`, `t103b`, `t103d`, `t104t`, `t104v`, `t104w`, and `t104y` have exited. No sessions or previews remain running from this build.
