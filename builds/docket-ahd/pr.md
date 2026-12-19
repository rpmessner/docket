## Summary

Tickets: docket-ahd
Design: None: nothing a user sees changes.

The agent-user undo tests no longer read the real machine's processes, so a stray process owned by the `agent` user can't fail every build's gate.

```diff
 scripts/test_agent_user.py (UndoTests)
-  test_undo_dry_run_makes_no_changes_and_cli_refuses_non_root_apply   # ran the CLI -> LiveSystem.processes()
+  test_undo_dry_run_proceeds_when_stub_reports_no_agent_processes     # FakeSystem, no processes
+  test_undo_dry_run_refuses_when_stub_reports_agent_processes         # FakeSystem, one agent-owned process
+  test_undo_cli_refuses_non_root_apply                                # exits in main() before any process read
```

No production code changed. The process seam already exists: the `System.processes()` protocol, with `LiveSystem` as the default and `FakeSystem` in tests. Only the CLI test went around it. The real refusal, where undo refuses while the agent user has processes, is unchanged.

## Evidence

- **Reproduced:** with a process owned by the real `agent` uid, the old CLI dry-run test's path exits 2 (`refusing undo while agent has running processes`), not the 0 it expected.
- **Unit tests:** `python3 -m unittest test_agent_user` passes, 34 tests.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

This is a test-only change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
