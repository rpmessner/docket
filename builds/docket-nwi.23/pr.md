## Summary

Tickets: docket-nwi.23
Design: none; nothing a user sees changes.

A new build or design round now uses its slot grant when docket sees any live terminal labelled with its ticket, whatever its turn state. A build that went idle before docket's next read no longer lapses its grant and pauses its project.

```diff
 on capacity read, for each granted ticket
-  if a Building terminal has its label   -> started
-  else if past the deadline              -> lapse, pause project
+  new build or design round:
+    live labelled terminal, any state     -> started (+ freed if already stopped)
+  fix round into an existing terminal:
+    working terminal                      -> started   (unchanged)
+  no eligible terminal by the deadline   -> lapse, pause project (unchanged)
```

Scratch and issue-chat terminals never count. The running count is unchanged: a stopped build doesn't hold a running slot, so the project's next ticket is granted on the same read.

## Evidence

- **Before:** `capacity --json` with a fake Herdr showing the build's terminal `done` recorded `["startable", "waiting", "granted"]` and lapsed at the deadline.
  **After:** the same read records `started`, `freed`, shows `running: 0`, and grants the project's next ticket.
- 72 slot tests pass (29 CLI, 23 history, 3 lifecycle, 17 rank), including: a launch going absent → working stays granted with no "started without a slot grant" warning; no terminal still lapses and pauses; issue-chat and scratch terminals don't count; replay writes no duplicate start or free.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at c43facb4 on base 793ad202.
- Nothing to try by hand: the change only shows when a build stops between reads. Follow-ups are filed separately (a round that ends between reads; a launch that reports idle before working).

## Merge Danger

**Door:** two-way

Reverting restores the old lapse rule; no new record types or JSON fields.

**Blast Radius:** slots

Only how grants are matched to starts; ranking, the running count and `--self` are untouched.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
