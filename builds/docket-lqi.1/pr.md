## Summary

The macOS window spec with the owner's five answers written in; nothing is pending any more. The draft merged as pull request 137; this is the reconciliation.

```diff
 docs/specs/macos.md
-  five choices marked pending, each using the builder's recommendation
+  M3  files: the same folders as on Linux, with a private runtime folder where the Mac has none
+  M5  launch: `docket ui` from the terminal first; later a locally installed Docket app for the Dock and notifications
+  M10 keys: Command-A/C/X/V, Command-[ and Command-] for history, Command-W and Command-Q
+  M15 captures: the owner takes Mac screenshots by hand when asked; builds never open or capture a window on the Mac
+  M16 checks: a hosted Mac job builds and runs the tests that need no display, beside Linux
```

M15 is the one answer that differs from the recommendation (it proposed offscreen captures by builds). The consequence is written through the spec: every interactive check on the Mac, including the first launch, is the owner's; a build that needs to see a native screen asks for one exact screenshot (which screen, which state, where the file goes) and reviews what it gets; rendered fixture tests still run where no desktop is needed, and are never presented as native evidence.

The report's slice table (A to T) is updated to match. Tickets are filed after this is accepted.

## Evidence

Nothing can be tried: this is a document.

- No "pending" marks remain in `docs/specs/macos.md`; each of the five question IDs is cited beside its answer.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

**Not verified:**
- Nothing was run on a Mac.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

Documents only.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
