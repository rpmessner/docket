## Summary

Tickets: docket-lqi.31

Design: None: nothing a user sees changes.

On the Mac, `tests::pull_hold_names_the_pull_without_a_step_until_merged_or_closed` failed on `listener.accept()` with WouldBlock. The test fixture was wrong, not the product.

```diff
 steps.rs setup(root)
-  fs::create_dir(root/docket)              // 0o755 under the default umask
+  DirBuilder::new().mode(0o700)            // what darwin::private_dir requires
+  assert root and root/docket are 0o700 before binding 123.sock (checked on Linux too)
 invoke, refused_command
+  .env_remove("DOCKET_WINDOW_PID")         // an inherited pid would hide 123.sock
```

On the Mac, `darwin::private_dir` refuses a runtime folder that isn't 0o700 (a deliberate rule, docket-lqi.4 and lqi.23), so the window notification added in docket-x44 never connected and the non-blocking `accept` found nothing. Linux doesn't check those permissions, so it passed there.

## Evidence

- **Before:** the new 0o700 assertions failed on Linux (`left: 0o755, right: 0o700`), reproducing the Mac's refusal.
- **After:** `cargo test -p docket-cli --test steps` 12 passed, including with an inherited `DOCKET_WINDOW_PID=999`. `scripts/gate.sh` passed.
- **Not verified here:** the Mac run; the coordinator asks the work_mac docket session for `check.sh --full` at this head.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

Test-only change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
