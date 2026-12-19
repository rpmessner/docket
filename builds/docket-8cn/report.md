# Report: docket-8cn

Approval and answer notices lost intermittently; a live, labelled coordinator reported unreachable.

## Summary

- **Routing fix (root cause of the false "unreachable"):** a labelled coordinator whose foreground is a child command (its agent app is set, but the foreground program is not the agent) failed the agent check. Its label route became `Unreachable`, scoped routing fell back to the repo route, and the notice had no address. Delivery still checks the agent state before every paste, so only the routing identity changed. Blocked, no-agent and ambiguous warnings are unchanged.
- **Silent loss fix:** a watched or unwatched approval with no coordinator address was recorded as `Receipt::Local`, with no paste, no journal entry and no retry. A refused approval paste also got no journal entry and no retry. These now persist and replay.
- **Uncertain approvals:** resent on refresh, capped at three resends (coordinator decision). After the cap the record stays `Uncertain` and the journal records `undelivered after 3 resends`.
- **Logging:** every failed approval attempt is journaled (`WakeFailed`) with its reason, including the no-coordinator case and a failed save. Successful attempts are not journaled (see Remaining).

## Which failure explains the observed losses

- **Routing (most likely).** A coordinator running a child command had no address at click time. The old code made that approval `Receipt::Local`: silent, unlogged and never retried. That matches "no notice, nothing logged, a later approval arrived" and the "no reachable coordinator" log for a live coordinator.
- **Refused paste.** A guard refusal (for example, the agent in an unexpected state) left a `Failed` receipt, no journal entry and no retry. Possible, same silent signature.
- **Uncertain paste.** Every watched-pull error was mapped to `Uncertain` and never retried or journaled. Also possible.
- I cannot tell which one hit the other machine without its journal. The answer losses are not explained by this: question notices already journal `NoticeFailed` on failure, so an answer loss needs a different cause or a silent success path I did not find.
- **Unverified:** the hypothesis that the foreground mismatch happens in live Herdr. The fixture reproduces it (`foreground: git`, `status.app: pi`); I did not observe it on a real coordinator.

## Commits (branch fix/docket-8cn-notice-loss)

- `7e5dcc59` fix(docket-8cn): keep a live labelled coordinator reachable while it runs a child command
- `c0f0c25e` fix(docket-8cn): keep failed approval notices until the coordinator takes them
- `37537bd8` fix(docket-8cn): resend an uncertain approval on refresh, capped at three

## Evidence

- Reproduction (failing first): `coordinator::tests::busy_coordinator_running_a_child_command_stays_reachable` failed with `None` expected `Some("t1")`, then passed after the fix.
- Store tests: `approval_is_kept_on_failure_and_dropped_on_delivery` (refused, uncertain, resend cap, success removal), `clean_approval_writes_no_local_state`.
- Existing fake-hc contract `input_tests::wake::watched_approval` (repo tree unchanged after a clean approval) passes. It is the reason persistence happens on failure only, not before send.
- Full suites: docket-window 805 passed; docket-core 134 passed. Clippy clean for `docket-core` and `docket-window` with `--all-targets --all-features`.

## Final gate

Closeout gate (run from `~/dev/utils/docket`, under the shared lock):

```
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-8cn --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Result: `check_gate docket-8cn: ok`, `gates fix/docket-8cn-notice-loss: ok`, exit 0, at HEAD `37537bd8`.

Direct run of `scripts/gate.sh` in the worktree at the same HEAD: exit 0. It covers `cargo fmt --check`, clippy (warnings denied), the workspace tests (805 window, plus the other crates), `cargo deny`, the lint floor, the guard text, and the Python unit tests (51 and 29, OK).

## Review notes

**Standards.** fmt and clippy clean. Changes follow the existing `Subject`/`Record` pattern in the deferred store. `Wake::Approved` reuses the existing approval wording (no wording change).

**Spec.**
- Logging: failures journaled. Success not journaled (open, see Remaining).
- Routing: fixed at the cause, with a seam test. End-to-end with a live fake coordinator not run (see below).
- Retry: refused and uncertain approvals are kept and replayed on refresh. Uncertain is capped at three resends, then recorded as undelivered. **Gap:** "undelivered" appears only in the journal, not as an on-screen indicator. The coordinator asked that the window show it; this is not done.

**Risk.**
- Persistence format: `notices.json` gains a `Subject::Approval` variant and a `resends` field (defaulted, so old books load). An older window build reading a book written by this build will fail to load it on the same checkout (`Could not save notices`). The store is per-machine, so this only matters during a mixed-version rollout.
- Timing deviation: the brief says persist before sending. Persisting before every approval writes `.git/docket` on clean approvals and breaks the watched-approval tree contract. I persist on failure only. A crash between send and persist can lose one approval (not covered). Coordinator accepted this.
- Concurrency: a direct successful send can race a replay of the same approval, producing a duplicate. The coordinator tolerates duplicates.
- Unwatched approvals replay the approval paste but not the owner copy (`approval_copy`). Owner copy is informational and is not resent.

## Unverified and not done

- **Window-level fake-hc test** of an approval retried after an unreachable coordinator (the brief's "How to check"). Not written. Covered instead by the routing seam test and the store tests.
- **Success logging** (`NoticeSent` or similar). Not added, per coordinator decision (wire change; older CLI readers fail on unknown kinds).
- **On-screen "undelivered" indicator** for capped uncertain approvals. Not done.
- The foreground-mismatch cause is unconfirmed against a live Herdr coordinator.

## Remaining work

Follow-up tickets for the coordinator to file (I did not create tickets):
1. Journal successful approval and answer notices, with a wire-compatibility plan for older CLI readers.
2. Show capped uncertain approvals as undelivered in the window.
3. Window-level fake-hc test for approval retry after the coordinator becomes reachable.

## Try it

Not user-facing (no visible change; Design: none). No preview, walkthrough or recording.

## Ticket

docket-8cn status untouched (claimed by coordinator).
