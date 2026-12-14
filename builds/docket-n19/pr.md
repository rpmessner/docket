## Summary

The merge approval comparison works again. It checks that docket's approval rule and the two guards that enforce it (the dotfiles Claude Code hook and the pi guard) give the same answer; since the hooks were reorganised it had reported all 573 cases as mismatches, so it proved nothing.

```diff
 .agents/skills/verify-merge/verify-merge.py
-  ran merge-approval.py as a script           (now a library: ran no check, read as "allow" every time)
+  calls its require_approval directly
-  wrapper run with a bare PATH and no config  (no shfmt, no configured checkout: "deny" every time)
+  wrapper and pi run in a temporary home with shfmt on PATH and a config listing the fixture checkout
-  wrapper checked only on some inputs
+  wrapper and pi checked on all 573 inputs
+  one side answering the same for every case = "harness fault", exit 2, no discrepancy list
```

Cause: the harness, not the guards. No guard or approval code changes; only `.agents/skills/verify-merge/` (script, a new test, skill text with new pins and who runs it when).

## Evidence

Nothing for the owner to try: a developer check.

- **Before:** `437 file sets (12 approve, 201 invalid), 136 command checks (0 conservative denials); 573 discrepancies`, exit 1.
  **After:** the same line with `0 discrepancies`, exit 0, against dotfiles hooks `6288f30` and pi guard `88af1fb` (re-run by the coordinator).
- New test: a side that always allows or always denies is reported as a harness fault (exit 2); a wrapper-only disagreement is a discrepancy (exit 1).
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

**Not verified:**
- It compares the sampled commands and fixtures, not arbitrary shell syntax or live GitHub.
- It is not part of the gate (it needs the dotfiles and skills repos present); the skill text says who runs it and when.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

Developer tooling only; nothing installed or run for users changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
