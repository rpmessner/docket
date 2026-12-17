## Summary

Tickets: docket-f0l

Design: None: nothing a user sees changes.

work_mac kept a backlog of waiting decision notices across reloads while its coordinator was reachable, failing with "Too many open files (os error 24)". Replay of waiting notices spawned one job per record, each taking its own Herdr snapshot.

```diff
 resume waiting notices (per checkout)
-  for each waiting record: spawn job -> Herdr snapshot -> paste
+  one replay worker per round
+    one Herdr snapshot
+    for each record: recheck ticket, reserve, paste
+    reload receipts once
+  failed snapshot: every record stays waiting; back off; overlapping refreshes join the running round
```

## Evidence

- Scratch HOME, fake hc, 300 waiting decisions, live coordinator, `ulimit -n 256`.
  **Before:** `Too many open files (os error 24)`, `ls=225 sends=85 waiting=215`; even serialized, 301 Herdr listings for one round.
  **After:** `ls=2 sends=300 waiting=0`, then `ls=1 sends=300 waiting=0` after restart; no error 24.
- `decision_backlog`: 300 distinct sends to the coordinator, none repeated after restart. `failed_round_backs_off`: 12 stay waiting through two failed snapshots, then all 12 delivered once.
- Existing at-most-once tests still pass (`only_one_reader_can_reserve_a_paste`, `uncertain_is_not_retried_at_repo`).
- `scripts/gate.sh` exited 0.
- Not tried: on work_mac itself; the check there is that the backlog drains after it installs this.

## Merge Danger

**Door:** two-way

**Blast Radius:** notice delivery

Delivery is now one paste at a time per checkout: slower for very large backlogs, never parallel.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
