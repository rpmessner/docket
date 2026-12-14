## Summary

Owner commands that change approval or park work are refused inside a build worktree and say where to run them. Before, such a command changed the shared approval record but edited only that worktree's ticket file, leaving the main checkout's copy open without Go (or parked with a Go mark).

```text
in a linked worktree, before anything is read or written      exit 2
  docket go ID --owner | go ID --clear --owner | go --migrate --owner
  docket triage ID park | bring-back | close-stale | still-wanted --owner
  docket check --clean-go --owner
  docket park-unmarked
message: names the main checkout path and repeats the command, quoted, to run there

unchanged: the same commands in the main checkout; read-only triage; `docket close` in a worktree;
           `check --clean-closed ID` (already main-only)
```

Approving from a worktree had the same fault in reverse (it reopened only the linked copy), so it is refused too. The window is not affected: it always acts on the configured main checkouts (confirmed by reading, not by a new test).

## Try it

Only reachable from a terminal inside a build worktree. From this branch's checkout, the report has two commands that build scratch repos with real worktrees and run all nine refusals; both should pass.

## Evidence

- **Before:** approving from a linked worktree exited 0 and left a Go mark on main's Backlog copy; the old linked-close test showed main's missing-Go warning.
  **After:** all nine commands, run from a nested folder of a real worktree, exit 2 and leave both ticket trees and the shared store byte-identical, including the first-ever grant when no store exists. The repeated command is checked with an apostrophe and a dollar sign in an argument.
- The same commands still work in the main checkout; two owners racing in main is still handled.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

**Not verified:**
- A hand-written config that lists a linked worktree as a project root is not normalised; the guarantee holds for roots added through docket.
- `park-unmarked` used to work in a worktree as a local repair. Anything in the skills repo that runs it there will now get exit 2; the skills coordinator has been told.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Nine command forms change from "works with a side effect" to "refused" in linked worktrees only.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
