## Summary

Tickets: docket-e7x.6
Design: None: nothing a user sees changes.

Mac debug and test builds link again. The window's test binary had an `__eh_frame` section over ld64's 16 MiB limit. The Mac check script now builds Cargo's dev profile, which tests inherit, at opt-level 1. That shrinks the unwind tables while keeping line tables and panic unwinding.

```diff
 scripts/mac/check.sh
   export CARGO_BUILD_WARNINGS=deny
+  on Darwin only: export CARGO_PROFILE_DEV_OPT_LEVEL=1   # test inherits dev
 release profile, Linux: unchanged
 docs/specs/macos.md
+  direct Mac cargo build/test: prefix CARGO_PROFILE_DEV_OPT_LEVEL=1
```

`scripts/mac/check.sh` is protected. The owner approved this edit in docket-q-d4adc48d7aa596c4.

## Evidence

- **Mac, at 585edeb1** (the Mac checks session; isolated checkout, scratch HOME and RUSTUP_HOME):
  - `scripts/mac/check.sh --full`: no `__eh_frame section too large` and no `linker_messages` lines.
  - These steps pass: Build the window and read a ticket; Compile workspace tests without opening a window; Window tests (offscreen); Platform tests; CLI tests; updater enrollment.
  - The only failure is `question_list_uses_the_validated_ticket_snapshot`, the known docket-vra bug, fixed in its own pull request. Rust: 1,922 passed, 1 failed.
- **Before:** the same check failed to link with the `__eh_frame` warning. On Linux, the linked window lib-test `.eh_frame` was 12,929,684 bytes at opt-level 0.
- **After:** 6,651,948 bytes at opt-level 1. The Linux window suite (1,052 tests) passes at opt-level 1, and a simulated Darwin and Linux run of the script checks that only Darwin dev gets the override.

## Merge Danger

**Door:** two-way

**Blast Radius:** mac-checks

Mac debug builds step through optimized code; release and Linux are unaffected.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
