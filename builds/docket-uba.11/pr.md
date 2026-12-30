## Summary

Foreman can now take a ticket to Done without a coordinator. It can report the checks that passed, merge ticket-records pull requests and close the ticket after the install. Three optional fields on existing `docket connect` messages do this. The wire version stays 2, and there is no new message. Field names were agreed with foreman's coordinator before the build.

```diff
 merge ask content {pull, commit}
+  checks: ["<command>", ...]   # commands that passed at that commit; recorded as `docket pull record-gate` does
+                                # project type needing no owner approval + all checks passed at the exact head -> approved at once
+  records: true                # ticket-records PR; answered at once by the existing records_only rule
 finish {outcome, commit, summary}
+  after_merge: ["<command>", ...]  # after-merge steps foreman ran and checked; closes the ticket
```

The refusals are what keep this safe:

```text
checks
  Production, protected paths, one-way changes  -> still wait for the owner
  missing or failed check                        -> not approved
  fresh pass overrides a committed fail          -> only at the exact live head
records: true
  any non-records file (paged past 100 files, renames checked)  -> refused
  files of a ticket with another open work PR (its own included) -> refused (merging them would void that PR's Approve)
  never moves the run ticket's card, never counts as the work merge or permission to finish
finish.after_merge
  work head not merged at the forge (records merges don't count) -> refused
  a known after-merge command missing  -> not_allowed quoting each missing command; run stays open for a retry
  omitted or empty                     -> today's Review handoff for a coordinator
```

`finish.commit` is the approved work head, not GitHub's merge commit. When a merge ask carries checks, docket also writes the usual `builds/<ticket>/gate-results.json` draft in the main checkout, and foreman's records round publishes it after the work merge. Docket closes the ticket file when `finish` arrives, and the next records round carries that change.

Tickets: docket-uba.11

## Evidence

- A separate adversarial review of the first commit found no way to get code approved without the owner, but it found three gaps:
  - a records-only verdict could close a ticket;
  - records asks had no open-build guard;
  - any non-empty `after_merge` closed the ticket.

  Each was reproduced on the earlier commit, then fixed in ddce99ed with a regression test. The records test does a real, clean base merge into an open visual work PR and shows the Approve going stale. A non-visual control shows the same merge keeps its Approve.
- Recorded conversations for each field are in `crates/docket-cli/tests/fixtures/connect.conversations`, alongside docket-uba.10's.
- `cargo test -p docket-cli --no-default-features --test connect`: 41 passed. Crate suites: 1,420 passed. Workspace Clippy with `-D warnings`, the format check and `docket check --all` pass.
- `scripts/gate.sh` passes in full at the head with an empty private `XDG_DATA_HOME`.
- `verify-merge` stops at an existing fixture mismatch: it expects `malformed` for retired v2 receipts, and docket reports `missing`. Both are refusals. The same stop reproduces on base 56536123.
- No live foreman, GitHub merge or install was run.

Nothing to try by hand: foreman starts sending these fields once this is installed.

## Merge Danger

**Door:** two-way. Rolling back removes the fields, and foreman then falls back to coordinator hand-offs.

This decides what merges without the owner. It only applies rules that already exist (`records_only`, project types that need no owner approval), now reachable over the connection.

**Blast Radius:** foreman merges and close-outs. Install docket before foreman sends the new fields, because an older docket ignores them.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
