## Summary

Two things agents kept tripping on are now stated, tested and documented. No behaviour of Approve, the merge guards or closeout changes, and nothing in the window changes.

```diff
 docket pull show <url> --json
+  "approval_store": "watch"      says which store the verdict was read from
   "approved"                     unchanged: true only for a valid receipt at that head
   after a merge: no live lookup is made; a valid receipt still reads true, a missing one false

 docket check --clean-closed <id>
-  hidden option; the warning said "run it there" without saying who
+  in check --help, --skill and the warning: coordinators run it, in the main checkout,
+  for a ticket already closed there; it only removes the leftover mark of closed work
```

The two-approval case (an older approval without a head, then one with a head) is now a test: only the one that names the head proves it; both stay readable as history.

## Evidence

Nothing to try by hand.

- **Before:** the JSON key and the help wording were absent (assertions failed). **After:** 63 focused tests pass.
- Gate: `scripts/gate.sh` exits 0 at this head (run by the build on the current integration tip).

**Not verified:**
- A consumer that rejects unknown JSON keys would need to allow `approval_store`; none is known.
- The approval-record build (docket-uj3) adds its own key to the same output; the two are reconciled when the second one merges.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

One added JSON key and help text.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
