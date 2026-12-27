## Summary

```diff
 gate_locks::tests::live_orphaned_holder_is_resolved_via_proc_fd
-  sleep 100 ms, 150 ms; inspect once; holder sleeps 5 s
+  start the orphan as `sleep 30 & echo $!`; poll until inspect names that pid (20 s);
+  every assertion prints what inspect returned; cleanup kills the sleep by pid
 slots::window::tests (fixture read)
-  read once; a sibling fork holding the lock gives Paused
+  poll until Ranked (60 s), as the window's next poll does
 input_tests::mermaid::the_design_pack_...
-  draw once; 2 s native draw deadline
+  redraw until the diagram shows (30 s); deadline 60 s under cfg!(test), 2 s in the app
```

Tickets: docket-cfm

Three tests failed under machine load and blocked unrelated publishes: the gate-lock test failed docket-ivk's publish three times and docket-n0r.12's once. Each now waits on a condition in place of a fixed sleep or a single try. The window's zero-wait slot-lock read is intended (it retries on the next poll), so only the test fixture changes there. The mermaid draw deadline stays 2 s in the app; only test builds get 60 s.

## Evidence

- **Before (failed/20 under 64 extra busy processes):** slots window 1/20, mermaid 3/20; the gate-lock test failed in the publish gates (`assertion failed: wait.holder.command.contains("sleep 5")`) though it did not reproduce locally.
- **After:** 0/100 for each test (five runs of 20 under the same load); the gate-lock test also 0/20 as part of the full parallel `docket-platform` test binary with `TMPDIR=/var/tmp` under load. Its publish-gate failure never reproduced locally, so if it recurs, the assertion now names the holder `inspect` saw. `scripts/gate.sh` and the three targeted test commands passed at the pinned head.

Nothing to try by hand: tests only, plus one test-build constant.

## Merge Danger

**Door:** two-way

**Blast Radius:** tiny

Test code, and a constant that differs only under `cfg!(test)`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
