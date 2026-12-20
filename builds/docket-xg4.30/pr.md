## Summary

Tickets: docket-xg4.30
Design: docket-xg4.30 docket-q-3ca773120ed7adda e9af42153497f3f666e8d10d23d87d361bf162318ebab093dadf98f5f477d513 Quiet bars
Visual change: docket-xg4.30/day-cells: Timeline titles align, approval sits beside the ticket ID with status on line two, the header is one legend line, and days show three states: Commit tile, Idle tile with a tick, short No activity bar (1198, dark).
Visual change: docket-xg4.30/dark-658: the same at 658, dark, including inherited approval.
Visual change: docket-xg4.30/light-1198: the marks and legend in light at 1198.
Visual change: docket-xg4.30/light-658: the same at 658, light.
Visual change: docket-xg4.30/day-tip: hovering a day shows its tip (commit plus note); before, there was no day tip.

```diff
 Timeline row
-  title (indent varies by marks) · status · approval · day cells (two states)
+  title (aligned)
+  ID · status · Approved / Approved via EPIC      [Commit][Idle][No activity]·Event
 header
-  two lines of legend and notes
+  Commit ¹  Idle  No activity  • Event   (¹ explains one-commit idle time on hover)
```

## Evidence

Made-up data, native window, 1198×800 and 658×800.

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 475b15544b4bb630a69d28cade0a7c0c700c1966

| Change | Before | After |
| --- | --- | --- |
| docket-xg4.30/day-cells | ![before](https://github.com/rpmessner/docket/blob/0100517e963e0f79a9bfe0a03d544780f0aefeac/docket-xg4.30/day-cells/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0100517e963e0f79a9bfe0a03d544780f0aefeac/docket-xg4.30/day-cells/after.png?raw=true) |
| docket-xg4.30/dark-658 | ![before](https://github.com/rpmessner/docket/blob/0100517e963e0f79a9bfe0a03d544780f0aefeac/docket-xg4.30/dark-658/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0100517e963e0f79a9bfe0a03d544780f0aefeac/docket-xg4.30/dark-658/after.png?raw=true) |
| docket-xg4.30/light-1198 | ![before](https://github.com/rpmessner/docket/blob/0100517e963e0f79a9bfe0a03d544780f0aefeac/docket-xg4.30/light-1198/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0100517e963e0f79a9bfe0a03d544780f0aefeac/docket-xg4.30/light-1198/after.png?raw=true) |
| docket-xg4.30/light-658 | ![before](https://github.com/rpmessner/docket/blob/0100517e963e0f79a9bfe0a03d544780f0aefeac/docket-xg4.30/light-658/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0100517e963e0f79a9bfe0a03d544780f0aefeac/docket-xg4.30/light-658/after.png?raw=true) |
| docket-xg4.30/day-tip | ![before](https://github.com/rpmessner/docket/blob/0100517e963e0f79a9bfe0a03d544780f0aefeac/docket-xg4.30/day-tip/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0100517e963e0f79a9bfe0a03d544780f0aefeac/docket-xg4.30/day-tip/after.png?raw=true) |

- **Before:** the rendered Timeline tests failed on the tip: titles shifted with their marks and the header took two lines.
  **After:** the Timeline tests pass and the after captures match the picked Quiet bars pictures.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 475b1554 on base 9d4c274f.

## Merge Danger

**Door:** two-way

**Blast Radius:** Timeline

Presentation only; which rows show and their status marks are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
