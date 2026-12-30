## Summary

Docket's coordinator guide now holds only what is special about docket. The build loop (starting, finishing and merging builds) is the shared `dispatch` guide's job, and the deleted workflow scripts are gone from it.

```diff
 docs/coordinator.md   (~2,700 words -> ~470)
-  launch.py / closeout.py / loop.md procedures, factory stages, dated incident notes
-  anything the shared dispatch guide already says
+  Work and release branches
+  Pictures: public pr-assets, sample data only, Mac pictures by owner step
+  Install and relaunch the owner's Linux window (write-lock wait, silent relaunch, ui state check, receipt)
 AGENTS.md
~  Coordinating: points at dispatch, and at coordinator.md for docket's own parts
+  State machines: when to use one (complicated flows only), not just how
```

Tickets: docket-46v

## Evidence

Docs only, so there's nothing to run.
- Each command left in the guide was checked through its `--help` or a read-only call. `install-receipt` prints usage instead of a help page.
- `bash -n` passes on both shell blocks, and both links resolve.
- `docket check` and `git diff --check` passed.
- The uncommitted edit to `docs/coordinator.md` in the main checkout was read; what was still true and docket-specific (the write-lock wait and the silent relaunch) is kept here.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

Coordinators reading the old guide's script steps would now find them only in git history; those scripts no longer exist.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
