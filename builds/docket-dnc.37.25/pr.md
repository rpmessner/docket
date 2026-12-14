## Summary

With six or more projects, the top bar shows every project that needs the owner, with its count, beside the picker. Before, only the selected and pinned projects were visible and the rest hid inside the menu.

```diff
 top bar, six or more projects
   pinned projects (unchanged, even when quiet)
+  each other project with something waiting: name + count, largest count first; click selects it
+  when they do not fit: as many whole buttons as fit, then "+N more need you"
+    opens the picker with those hidden projects listed first
   picker (unchanged)
 top bar, up to five projects: direct buttons, unchanged
```

```diff
 crates/docket-window/src/view/
 ├── picker.rs
+└── picker/shortcuts.rs   # which waiting projects fit in the row, and the overflow
```

Spec decision 44 gains this rule. What All projects scopes is docket-dnc.37.26, not this change.

## Try it

After the coordinator installs this and restarts the window: with your six projects, any project with a question, step, pull request or Go item waiting shows in the top bar with its count without opening the menu. Click one to switch to it. Narrow the window: the rest collapse into **+N more need you**, which opens the menu with those first.

## Evidence

- **Before:** both new width tests failed, the waiting project missing from the bar.
  **After:** seven picker tests pass, including the unchanged five-project and twenty-project cases and quiet pins keeping their place; rendered tests check order, bounds, selection by click and Enter on the overflow.
- Gate: `scripts/gate.sh` exits 0 on this branch merged with the integration branch (re-run by the coordinator). No protected file changed.

Made-up data (six projects, three with something waiting), offscreen captures:

| Before | After |
| --- | --- |
| ![before 1198](https://github.com/rpmessner/docket/blob/90cd544c28294b3339f86b7e479363c95195e792/docket-dnc.37.25/before-1198.png?raw=true) Wide: only the picker | ![after 1198](https://github.com/rpmessner/docket/blob/90cd544c28294b3339f86b7e479363c95195e792/docket-dnc.37.25/after-1198.png?raw=true) Wide: the three waiting projects with counts |
| ![before 658](https://github.com/rpmessner/docket/blob/90cd544c28294b3339f86b7e479363c95195e792/docket-dnc.37.25/before-658.png?raw=true) Narrow | ![after 658](https://github.com/rpmessner/docket/blob/90cd544c28294b3339f86b7e479363c95195e792/docket-dnc.37.25/after-658.png?raw=true) Narrow: one fits, then +2 more need you |
| new | ![overflow](https://github.com/rpmessner/docket/blob/90cd544c28294b3339f86b7e479363c95195e792/docket-dnc.37.25/after-658-overflow.png?raw=true) The overflow opens the menu with the hidden two first |

**Not verified:** the installed window on the owner's desktop with his real projects.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Top bar layout in picker mode only. Nothing is stored; no data or actions change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
