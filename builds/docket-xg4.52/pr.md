## Summary

In All projects, the footer's capacity controls no longer run past the right edge at mid widths. From 860 px until the full row fits (860-1027 px) the footer uses the short wording the narrow window already has, with 8 px gaps; the tooltip keeps "Limit for all projects: 10". Below 860 px and from 1028 px up nothing changes.

```diff
 all-projects footer, 860-1027 px
-  … | 7 running in all projects  [Limit for all projects: 10 ▾]   (clipped)  docket: 2 of 3 (pushed off)
+  … | 7 running  [Limit: 10 ▾] | docket: 2 of 3
```

**The range is 860-1027 px, wider than the 860-914 px in the design question.** The design round measured only the Limit button; on main the repo share ("docket: 2 of 3") is also pushed off the footer from about 944 to 1017 px. The picked short wording fixes both, so it runs until the full row fits. The 960 px pair below shows that case.

Tickets: docket-xg4.52
Design: docket-xg4.52 docket-q-709e0580e2380f66 465ebbc2a54895af9b7f990d169985ced6c00cd61311fe37f64b766e7cb411b5 Short wording 860-914 px (mockup)
Visual change: docket-xg4.52/width-860-dark: short wording, nothing clipped, 860 px
Visual change: docket-xg4.52/width-900-dark: short wording instead of the clipped Limit button, 900 px (extra: the repo share at 960 px)
Visual change: docket-xg4.52/width-914-light: short wording, share visible, 914 px light
Visual change: docket-xg4.52/width-1198-dark: unchanged full wording, 1198 px

- `view.rs`: `ALL_PROJECTS_FULL_FOOTER_WIDTH`; the all-projects branch of `footer` picks the short row below it.
- `builds.rs`: 8 px gap in that range.

## Evidence

- `all_projects_footer_controls_stay_inside_the_footer_from_600_to_1198`: 20 px steps plus every 1 px from 840 to 1040; the running status, Limit button and repo share stay inside the footer and don't overlap.
- `all_projects_footer_uses_short_limit_wording_from_860_until_the_full_row_fits`: wording at 858, 860, 900, 914, 960, 1027, 1028 and 1198 px, the full-wording tooltip and the 8 px gap.

Pictures: real `docket ui` in a private headless Sway with made-up data; before is a separate build of main, after is this head; footer crops.

Captured: 817b4155200cfae0b94d04d05acab84165a58a85 62566b86d8f9b9a76c12e670fa6b27743caa955e

Final gate: `scripts/gate.sh` through `closeout.py gate`, passing.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

- The step-down is a fixed width, not a measured row, so a very long repo name could still crowd the row; the repo share has a max width.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
