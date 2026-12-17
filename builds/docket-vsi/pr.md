## Summary

Tickets: docket-vsi

Design: None: nothing a user sees changes.

The macOS build printed one warning (an unused `Path` import in `docket-platform`'s non-Mac fallbacks), and nothing stopped it because the Linux gate never compiles the Mac code. Now:

```diff
 crates/docket-platform/src/…/unavailable.rs
-use std::path::Path;                        // compiled everywhere, used only off macOS
+#[cfg(not(target_os = "macos"))] use …Path; // alongside File, where it is used
 .github/workflows/macos.yml (Mac job)
+  CARGO_BUILD_WARNINGS: deny                 // builds and every test step
```

The workflow change is a lint setting; the owner approved it (docket-q-cc3effa9b2e14b82).

## Evidence

- A Darwin type-check of the affected module with warnings denied failed before and passed after; Linux `scripts/gate.sh` exited 0.
- GitHub's full macOS run on this branch, with warnings denied: success (https://github.com/rpmessner/docket/actions/runs/49971223092).

## Merge Danger

**Door:** two-way

**Blast Radius:** Mac CI (a future Mac-only warning now fails the run)

🤖 Generated with [Claude Code](https://claude.com/claude-code)
