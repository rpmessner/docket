## Summary

Tickets: docket-nwi.18
Design: docket-nwi.18 docket-q-9073b161f99a12e4 acf3825a576151edf95eb2c5c0f3cb862f589b9b67f51c3fa4dde200bf4b461b Allocation
Visual change: docket-nwi.18/full: the footer reads running, granted and waiting from the machine's capacity, with Builds at the full total.
Visual change: docket-nwi.18/lent: the footer adds how many slots are lent to other projects.
Visual change: docket-nwi.18/panel: the Builds menu shows Total, Guaranteed (with the repos) and Shared above the repo cap stepper.
Visual change: docket-nwi.18/crowded: when more projects share than there are slots, the menu says so ("4 projects share 1 slot").
Visual change: docket-nwi.18/error: a denied repo cap write shows its error in the menu.
Visual change: docket-nwi.18/far: the Workshop pane shows its own machine's allocation, never Local's.

The Builds footer and menu show how the machine's build slots are shared, read from the same place as `docket capacity`.

```diff
 footer
-  Builds: N
+  6 running · 1 granted · 3 waiting · 2 lent   [Builds: 8]
 Builds menu
+  Total, Guaranteed (which repos), Shared
   repo cap stepper, Clear, save (unchanged)
 far pane (Workshop)
+  reads its own machine's allocation, never Local's
```

## Try it

From the nwi.18 worktree, run `.pi/capture/drive.py panel far` (see report-r2.md for the exact command). It seeds throwaway repos in a private headless Sway, so nothing touches your window. Expect Local: Total 8, Guaranteed 3, Shared 5; Workshop: Total 5, Guaranteed 2, Shared 3.

## Evidence

Made-up data, dark, 1198×760.

Captured: fd7d5635b5dca69fc93b991c6cb367b2aac1bc21 a7803b5a9891f5ff3d0212281ff271d4da071897

| Change | Before | After |
| --- | --- | --- |
| docket-nwi.18/full | ![before](https://github.com/rpmessner/docket/blob/d33ae3062e33f84ca1d93716d1aad5e53ba47b87/docket-nwi.18/full/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d33ae3062e33f84ca1d93716d1aad5e53ba47b87/docket-nwi.18/full/after.png?raw=true) |
| docket-nwi.18/lent | ![before](https://github.com/rpmessner/docket/blob/d33ae3062e33f84ca1d93716d1aad5e53ba47b87/docket-nwi.18/lent/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d33ae3062e33f84ca1d93716d1aad5e53ba47b87/docket-nwi.18/lent/after.png?raw=true) |
| docket-nwi.18/panel | ![before](https://github.com/rpmessner/docket/blob/d33ae3062e33f84ca1d93716d1aad5e53ba47b87/docket-nwi.18/panel/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d33ae3062e33f84ca1d93716d1aad5e53ba47b87/docket-nwi.18/panel/after.png?raw=true) |
| docket-nwi.18/crowded | ![before](https://github.com/rpmessner/docket/blob/d33ae3062e33f84ca1d93716d1aad5e53ba47b87/docket-nwi.18/crowded/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d33ae3062e33f84ca1d93716d1aad5e53ba47b87/docket-nwi.18/crowded/after.png?raw=true) |
| docket-nwi.18/error | ![before](https://github.com/rpmessner/docket/blob/d33ae3062e33f84ca1d93716d1aad5e53ba47b87/docket-nwi.18/error/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d33ae3062e33f84ca1d93716d1aad5e53ba47b87/docket-nwi.18/error/after.png?raw=true) |
| docket-nwi.18/far | ![before](https://github.com/rpmessner/docket/blob/d33ae3062e33f84ca1d93716d1aad5e53ba47b87/docket-nwi.18/far/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d33ae3062e33f84ca1d93716d1aad5e53ba47b87/docket-nwi.18/far/after.png?raw=true) |

- **Before:** footer tests failed on `Builds: 1`, the ranked line, and the busy and lent notes.
  **After:** 30 remote and 31 slots tests pass, plus the window input tests; the crowded menu says "4 projects share 1 slot" when Total is one.
- The first gate caught plain remote overviews sending a grant notice; ranking moved to a separate request, and the original ready-delivery test passes unchanged.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 5938cb53 on base 7eb28887; 60b378a0 changed one label and a7803b5a merged fd7d5635 cleanly, focused tests passing.

## Merge Danger

**Door:** two-way

**Blast Radius:** footer

An allocation read never grants or lifts a slot. A peer without the new ranking request shows the old footer.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
