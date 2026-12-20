## Summary

Tickets: docket-yz6
Design: docket-yz6 docket-q-97f275e5eab56c5f 9a889edb44237cbaf26103c5fc2a8e30b6998f9ab53f46a8c33f3a8bf2d92317 Ticket mark
Visual change: docket-yz6/board: a hold the window can't read no longer blanks the project; only its ticket shows in Blocked as "Held · state unknown" with a "Hold unreadable" mark (1198).
Visual change: docket-yz6/board-narrow: the same at 658.
Visual change: docket-yz6/reader: that ticket's reader says "Update docket to read it." under its title, with no approval footer or "No blockers" (1198).
Visual change: docket-yz6/reader-narrow: the same at 658.
Visual change: docket-yz6/questions: Questions shows a per-record warning above the readable questions; the unreadable one has no answer controls (1198).
Visual change: docket-yz6/questions-narrow: the same at 658.

```text
load project
  hold record unreadable (e.g. a field from a newer docket)
-   whole project fails: Board and Questions empty; ready/capacity/stalled exit 2
+   that ticket: held, state unknown; never ready, unclaimed or granted a slot
+   everything else: loads normally
+   stalled: reports the unreadable hold, doesn't call the ticket stalled
+   capacity: still counts a build Herdr reports running
```

Records are still decoded strictly and never rewritten. Unreadable evidence can't make a ticket startable or approve anything: Go marks and approvals stay fail-closed, and the window never uses a partial question list as pull, design or research approval evidence.

## Try it

After install, nothing changes unless a project holds a record from a newer docket. The pictures below show that case with made-up data.

## Evidence

Made-up data (two scratch repos), native window in headless Sway, 1198×800 and 658×800.

Captured: 1b77418e4fa020dde62be9b24967378f99176d11 848e74c17225d43d728d8970dfc02b5575675e9c

- **Before:** the core test failed at `Repository::load` on `unknown field future_field`; on the tip binary, `ready --go`, `ready --go --unclaimed`, `capacity` and `stalled` all exited 2 with no rows.
  **After:** 14 core slot-hold and question tests pass; the CLI regression shows the held pickup can't reuse a grant and running work is still counted. verify-merge passed with 0 discrepancies across 441 file sets and 137 command checks.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 848e74c1 on base 1b77418e, with the verify-merge unit tests and the full verify-merge run (30-minute limit under load). The one conflict (drawer.rs) keeps the unreadable status first, then the new epic child-progress row, backlog metadata and the status pill.

## Merge Danger

**Door:** two-way

**Blast Radius:** record loading

Touches how holds and questions load. An unreadable step record is not covered yet (filed separately).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
