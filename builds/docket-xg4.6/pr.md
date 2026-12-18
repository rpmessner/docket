## Summary

Tickets: docket-xg4.6
Design: docket-xg4.6 docket-q-1f80ea40f6a78b35 5f07c4bbec2c35c4ebb256d958c0db581f92cb7248f206b4676cb988cef9159a Project side
Visual change: docket-xg4.6/1198-dark: the Review request button on the project side of the top bar (1198 dark).
Visual change: docket-xg4.6/1198-light: the Review request button on the project side of the top bar (1198 light).
Visual change: docket-xg4.6/658-dark: the Review request button on the project side of the top bar (658 dark).
Visual change: docket-xg4.6/658-light: the Review request button on the project side of the top bar (658 light).

The "Review <repo>" request button leaves the machine group, where it looked like a selected machine tab, and moves to the project side of the top bar as a plain secondary button with a leading +.

```diff
 top bar, 1198
-  [Local] [studio] [mini] [+] [Review atlas-web]          [acme] [beacon] [cobalt] [Projects]
+  [Local] [studio] [mini] [+]        [+ Review atlas-web] | [acme] [beacon] [cobalt] [Projects]
 top bar, 658
-  row 1: machines … [Review atlas-web]
+  row 1: machines …                     [+ Review atlas-web]   (flush right)
+  row 2: projects
```

## Evidence

Captured: c3af265c3f3115478a220ae0919232c088c568b7 e242a0edd3696666898af89c6e7e23d3f2a9787f

Made-up data, 658 and 1198, dark and light (captures at 2x).

- **Before:** `request_button_uses_project_side_and_secondary_style` failed (Review sat beside the machine group at 658).
  **After:** it passes, with all 12 `topbar`, 3 `onboarding` and 13 `kit` window tests, including `request_button_fits_with_many_projects_and_opens_by_keyboard`.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** top bar

Layout only; the request it sends is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
