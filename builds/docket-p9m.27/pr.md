## Summary

Tickets: docket-p9m.27

Coordinators that don't use closeout.py can now record a gate result for a pull request head, and `docket pull show` reads it as gate evidence. A passing record lets prototyping and personal projects merge as their settings say, without waiting for an Approve those settings don't need.

```diff
 coordinator, after the full checks
+  docket pull record-gate "$url" "$head" pass 'scripts/gate.sh'
+    -> builds/<ticket>/gate-results.json  (published on chore/<ticket>-records)

 pull show -> gate_requirement
   loop.md stage log (unchanged, until nothing writes it)
+  gate-results.json: pass at the exact head, or carried across tree-preserving clean merges
+  fail, another head, malformed or unreadable -> no gate evidence
```

`records_only` is unchanged: it uses required GitHub checks, not gate evidence. The ticket said otherwise; that was a mistake in the ticket.

## Try it

In the worktree, run `cargo test -p docket-cli --no-default-features --locked --test receipt gate`. The tests build scratch repositories and check:
- a pass at the exact head;
- a fail;
- a malformed record;
- carry across a clean merge;
- a tree change that refuses carry;
- a second checkout reading only the published Git records.

## Evidence

- **Before:** a new-route build in a prototyping project, with no loop.md, gets `approved: false, reason: missing` (form-engine PR 91).
- **After:** a recorded pass at that head satisfies the gate rule. The carry test first reproduced a false pass when a live legacy gate said fail; the final code refuses it.
- The focused CLI suites pass: 140 tests across the binary, receipt and help suites.
- Workspace Clippy with `-D warnings`, fmt and `docket check` pass. The `verify-merge` comparison found 0 discrepancies before the last help-text adjustment.
- The repo's full checks, including `verify-merge`, run once, just before the merge, on the final code merged with main.

## Merge Danger

**Door:** two-way

A new command and a new optional file. Existing loop.md evidence reads as before.

**Blast Radius:** merge checks

A wrong read could let a prototyping or personal PR merge on a failed or stale gate. Anything unreadable gives no evidence, and the record never stands in for an Approve where Approve applies.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
