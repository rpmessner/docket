## Summary

Tickets: docket-lqi.32, docket-lqi.33

Design: None: nothing a user sees changes.

Two Mac-only test failures, each traced to a product cause as well as a test cause.

```diff
 colour tests ("missing e6e9ef" at colours.rs:41)
   Mac: theme follows the system appearance; headless windows always report Light
-  a test's explicit Dark theme was replaced by Light at render
+  Theme::pinned(): an explicitly set theme survives the system appearance
+  Shell::shot pins the window's real appearance, so an offscreen capture of a
+  Dark Mode window is no longer rendered Light (product bug on the Mac)

 wake tests flaky under heavy load
-  delivery::get 500 ms for two hc calls; herdr-app status 2 s
+  delivery::get 5 s (asker()'s name lookup keeps 500 ms, so `question new` stays under 2 s)
+  herdr-app status 5 s
+  test recorders get a 30 s scan budget; production and Mac budgets unchanged

 updater schedule CLI test (docket-lqi.33, found by work_mac's check of this pull request)
-  updater_schedule.py subprocess saw darwin and tried to build Docket.app with the fake cargo
+  runs the entry point as Linux, like the in-process tests that patch sys.platform
```

## Evidence

- **Before:** `theme::tests::pinned_theme_survives_system_appearance_in_headless_windows` reproduced the exact `0xe6e9ef` vs `0xeff1f5` mismatch on Linux under the Mac theme source; `tests/herdr_snapshot.rs` with 300 ms per `hc` call failed with "hc timed out".
- **docket-lqi.33:** forcing the subprocess to darwin on Linux reproduces work_mac's `FileNotFoundError` for `current/receipt.json`; as Linux, all 32 updater checks pass.
- **After:** both pass; `scripts/gate.sh` passed.
- **Not verified here:** the Mac run; the coordinator asks the work_mac docket session for the four tests alone and `check.sh --full` at this head.

## Merge Danger

**Door:** two-way

**Blast Radius:** Mac-theme

Longer timeouts only delay a failure report when Herdr is down; the theme change affects explicitly set themes and offscreen captures.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
