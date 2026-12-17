## Summary

Tickets: docket-4xg

Design: None: nothing a user sees changes.

`docket pull check-body` and the Pull requests screen now accept a pull request for a ticket whose look the owner described in words (`visual: specified`, no `design` label), so the far tab restyle (docket-21m) can publish.

```diff
 check_body(body, base, head, tickets)
-  design ticket: missing           (only picked-option tickets counted)
+  specified ticket, no design label, one "Design: Specified: the owner described the look"
+    approved changes = its own "Visual change: TICKET/NAME:" lines
+    each needs a Before/After row with pinned pictures from this repo's origin
   picked-option tickets: unchanged
```

The 16-picture limit stays the same for both kinds.

## Evidence

- **Before:** two new tests failed with `design ticket: missing`, `Specified:: Design: unexpected` and `Evidence: unapproved name in`, the same refusal docket-21m's publish hit.
- **After:** they pass. A CLI test runs `pull check-body --json` on the body closeout posts (8 changes, 16 pinned URLs) and gets no gaps. It is refused for a missing Specified line, a ticket with the `design` label, a row not named on a Visual change line, and pictures from another repository.
- `scripts/gate.sh` exited 0; picked-option and proposal-image tests unchanged and passing.
- Not run: a live publish; that is docket-21m's next step once this is installed.

## Merge Danger

**Door:** two-way

**Blast Radius:** pull request checks

A body cannot make its ticket specified or choose the trusted repository: both come from the ticket store and the checkout's origin.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
