## Summary

Tickets: docket-xg4.10
Design: docket-xg4.10 docket-q-3304b03e87737652 992b52bb0d3dfd975e8f5ae650cc4ef467e9effd850af56d2d858f13bbaaaa3e Monogram and hue
Visual change: docket-xg4.10/1198-dark: the top bar pins All projects first with a divider, and repo badges show two-letter monograms in their own colours.
Visual change: docket-xg4.10/1198-light: the same top bar in light.
Visual change: docket-xg4.10/658-dark: at 658 the pinned chip reads "All", and the repo badges still fit.
Visual change: docket-xg4.10/658-light: the same at 658 in light.

The owner's pick, Monogram and hue. All projects was easy to lose among the repos, and docket and dotfiles both showed a "d".

```diff
 top bar (local and remote)
-  [d docket 6] [d dotfiles 3] [s skills 4] ... All projects somewhere in the list
+  [≡ All projects] | [DC docket 6] [DT dotfiles 3] [SK skills 4]
+    below 900 px: [≡ All] (full name as tooltip and accessible label)
```

- Monograms come from the repo name and tell apart names that share a first letter (dockyard DC, dotcraft DT).
- Each repo gets a steady colour from a six-colour set for dark and one for light. Tint, edge and ink are solved to at least 4.5:1 against the bar and the active wash.
- All projects is always present, so the repo chips don't shift.

## Evidence

Captured: a354ddea21913648f4631edab8728c9380d11a54 ec0760e10075dbd2d54aa8aec595bd43748fd3ac

Made-up projects (dockyard, dotcraft, skyline), dark and light, 658 and 1198.

- Tests: monograms differ for shared-prefix names; badge colours are steady and meet AA in dark, light and two low-contrast themes; the top bar keeps chip positions and keyboard order (topbar 16, projects 30, repo 25, machines 51).
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** top bar

Looks and chip order in the local and remote top bars. Keyboard shortcuts are unchanged. Badge colours are computed from theme values, not fixed in code.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
