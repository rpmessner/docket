## Summary

Tickets: docket-nwi.43
Design: None: nothing a user sees changes.

A ticket's visual-change answer must be `Yes` or `No` alone on its line. `docket check`, `docket update --body` and `docket new` now refuse an answer like `Yes: the header moves`. The refusal names the ticket and says to write Yes or No alone.

```diff
 ## Visual change
   Yes | No | Specified + quoted lines   -> accepted, unchanged
-  "Yes: <words>" / "No (<words>)"       -> accepted, read ambiguously
+  "Yes: <words>" / "No (<words>)"       -> refused: write Yes or No alone, details below it
```

## Evidence

- **Before:** all three refusal tests failed:
  - `check` returned `valid: true`;
  - updating an approved ticket saved the malformed answer;
  - `new` gave only the generic visual-answer message.
- **After:** `work_approval` passes 15/15, covering all three refusals, the files left unchanged on refusal, and the three valid answers through `new`, `check` and `show --json`.
- **Existing tickets:** the rebuilt `docket check` found exactly one ticket that would now fail (docket-yvy). It was repaired in the main checkout, and `check` is clean.

## Merge Danger

**Door:** two-way

**Blast Radius:** ticket-validation

A ticket in another repo with "Yes: …" on that line fails `docket check` until it is rewritten. The message names the fix.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
