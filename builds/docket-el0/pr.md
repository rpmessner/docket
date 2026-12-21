## Summary

Tickets: docket-el0
Design: Specified: the owner described the look

> it'd be nice to have the number of notifications appear over the icon in osx
> in both the command tab & dock

Visual change: docket-el0/dock-badge-3: with 3 things waiting, the Dock icon shows a red 3.
Visual change: docket-el0/dock-badge-99-plus: with 100 or more, the badge reads 99+.
Visual change: docket-el0/dock-badge-cleared: when nothing is waiting, the badge goes away.

On macOS, docket's Dock icon shows a badge with the number of things waiting on you.

```text
window model changes (any project, including in the background)
  count = questions + steps + pull requests + Go approvals, across all projects
          (the same sum Needs you uses)
  0       -> no badge
  1..99   -> "N"
  100+    -> "99+"
  NSApplication.dockTile.badgeLabel = label   (main thread)
```

Linux is unchanged: there's no Dock, and the code sits behind `cfg(target_os = "macos")` in docket-platform.

## Evidence

Captured: b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034 d3c34324373c5e56bc652efdd1d19b07c82c11ea

Dock crops from work_mac in dark appearance, taken by `scripts/mac/capture-dock-badge.py` from a clean checkout at the head with the integration tip as baseline, made-up data. Each shows only docket's scratch icon and a strip of the Dock behind it; the owner allowed these crops off the Mac.

- **Before:** `dock_badge_clears_at_zero_and_caps_at_99_plus` failed (`None` instead of `Some("1")`); `dock_badge_follows_decisions_across_projects_without_rendering` failed while the count followed only the selected project (`[1, 2, 1]` instead of `[2, 3, 4, 3, 2]`).
  **After:** both pass; the window test opens no window and follows the count as items arrive and are answered across projects. On the Mac: no badge, then 3; no badge, then 99+; no badge in either for cleared.
- The capture script's own suite (35 tests, including a Swift test for full-screen Dock windows) passes on work_mac.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at d3c34324 on base b6c30477.
- **Not verified:** the Command-Tab switcher. macOS draws the Dock badge there too, but the run skipped the attended `--command-tab` check.

## Merge Danger

**Door:** two-way

**Blast Radius:** macOS Dock icon

Mac only. The capture script needs the Dock showing and the Accessibility and Screen Recording permissions on the Mac that runs it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
