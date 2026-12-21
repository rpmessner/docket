## Summary

Tickets: docket-8cn
Design: None: nothing a user sees changes.

Approval notices could be lost without a trace. Three paths dropped them silently; each now keeps the notice and retries it, and every failure is journaled.

```text
approval notice
  no coordinator address at click time   was: Receipt::Local, nothing sent, logged or retried
                                         now: kept, journaled (WakeFailed), retried on refresh
  paste refused (guard, agent state)     was: Failed, no journal, no retry  -> now kept, journaled, retried
  outcome uncertain                      was: Uncertain forever, no journal -> resent on refresh, at most 3,
                                              then journaled "undelivered after 3 resends"
  delivered                              nothing written (as today)
routing: a labelled coordinator whose foreground is a child program (status.app set,
  foreground differs) stays reachable instead of falling back to "no reachable coordinator"
```

## Evidence

- `busy_coordinator_running_a_child_command_stays_reachable`: failed first (`None`, expected `Some("t1")`), passes now.
- `approval_is_kept_on_failure_and_dropped_on_delivery` (refused, uncertain, the resend cap, removal on success) and `clean_approval_writes_no_local_state`.
- `input_tests::wake::watched_approval` still passes: a clean approval leaves the repository unchanged. That is why notices are saved only on failure, which leaves one gap: a crash between sending and saving can lose a notice.
- Full gate recorded with closeout at the head.

Not explained, and not claimed fixed:
- Which path hit the other machine: its journal would say. With this change, the next loss leaves a WakeFailed entry.
- The lost question answer: answer notices already journal failures, so that loss needs a different cause.
- The routing case was reproduced with a fake Herdr only. A real Claude Code coordinator running a command still shows the agent in the foreground (checked on this desktop), so it applies to a coordinator that hands the foreground to an interactive program.

Successful sends are not journaled yet; that needs a new journal entry type, which older readers on other machines would reject, so it's a separate change.

## Merge Danger

**Door:** two-way

**Blast Radius:** approval notices

A coordinator may now get the same approval notice more than once (up to three resends of an uncertain one); coordinators re-verify approvals, so a duplicate does no harm.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
