## Summary

Tickets: docket-ad1

On a Mac, the full Mac check ran one updater test that built, codesigned and opened a scratch Docket.app (live bundle id) through LaunchServices. Its schedule subprocess now runs as Linux, like the headless entry-point test already did.

```diff
+AS_LINUX = "...; sys.platform = 'linux'; ...; runpy.run_path(script)"

 test_cli_entrypoint_headless_trigger_offline_and_incompatible
-  linux = "...same wrapper..."
-  cmd = [python, '-c', linux, script, ...]
+  cmd = [python, '-c', AS_LINUX, script, ...]

 test_cli_relaunch_handoff_closes_old_window_and_verifies_new_revision
-  base_cmd = [python, script, ...]
+  base_cmd = [python, '-c', AS_LINUX, script, ...]
```

## Evidence

- `cargo test --locked -p docket-cli --test updater` on Linux: the Python updater suite reports OK and `local_rollout` passes.
- Full gate recorded with closeout at the head.
- Found by the work_mac check of docket-iim at c3af265c: `scripts/mac/check.sh` passed; the session stopped before `--full` because this test would open an app.

**Not verified:** the full Mac check at this head. The work_mac session runs `scripts/mac/check.sh --full` and the CLI updater test here before merge.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

Test-only. On Linux the subprocess already ran as Linux, so behaviour there is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
