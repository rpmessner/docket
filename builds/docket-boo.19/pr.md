## Summary

Clicking Close epic now puts Confirm in the same spot, with Cancel to its left; the question takes the place of "Finished · N closed".

```diff
 finished_controls (backlog.rs)
   Resting:     [Finished · 8 closed ............ Close epic]
-  Confirming:  [Close epic? Undo reopens …]
-               [Confirm] [Cancel]                 # new row below, on the left
+  Confirming:  [Close epic? Undo reopens … .. Cancel  Confirm]   # same row; Confirm where Close epic was
```

Words and the confirmation step are unchanged. The question can shrink and wrap on the left; the buttons stay on the right. `epic_confirmation` (Home's row menu, the compact map tile) uses the same function and still fits. The direct Finished row is on Graph (list and Epic map); Home opens the same confirmation from its row menu, unchanged.

Tickets: docket-boo.19
Design: Specified: the owner described the look
Visual change: docket-boo.19/confirming: Confirm takes Close epic's place on the right, Cancel to its left (wide)
Visual change: docket-boo.19/narrow: in a narrow window the question wraps on the left and both buttons stay on the right

## Try it

Graph → Epic map, filter to Finished and open an epic whose tickets are all closed. Click **Close epic**: Confirm appears exactly where Close epic was, Cancel to its left, and the graph below does not move. Click **Cancel**: Close epic is back in the same spot. Tab reaches both buttons.

## Evidence

Made-up repo in a private Sway session, normal dev builds on both sides, same theme and stub services, 1200 px wide and 410 px narrow.

Captured: 404e9d7f13935e70cd0da2dd3704a87e75f7209c 737e24c9072089efb06fd824d10fed2082002147

| Change | Before | After |
| --- | --- | --- |
| docket-boo.19/confirming | ![before](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/confirming/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/confirming/build-after.png?raw=true) |
| docket-boo.19/narrow | ![before](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/narrow/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/narrow/build-after.png?raw=true) |

The wide graph below the row is pixel-identical before and after, and Cancel restores the row pixel for pixel.

Other states: resting row before ![before resting](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/extras/build-before-wide-resting.png?raw=true) / after ![after resting](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/extras/build-after-wide-resting.png?raw=true) · after Cancel ![cancelled](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/extras/build-after-wide-cancelled.png?raw=true) · keyboard focus on Cancel ![focus cancel](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/extras/build-after-keyboard-cancel.png?raw=true) and Confirm ![focus confirm](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/extras/build-after-keyboard-confirm.png?raw=true) · narrow resting ![narrow resting](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/extras/build-after-narrow-resting.png?raw=true), cancelled ![narrow cancelled](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/extras/build-after-narrow-cancelled.png?raw=true), focus ![narrow focus cancel](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/extras/build-after-narrow-keyboard-cancel.png?raw=true) ![narrow focus confirm](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/extras/build-after-narrow-keyboard-confirm.png?raw=true) · Home's menu confirmation before ![home menu before](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/extras/build-before-home-menu.png?raw=true) / after ![home menu after](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/extras/build-after-home-menu.png?raw=true) · compact map tile before ![map tile before](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/extras/build-before-map-tile.png?raw=true) / after ![map tile after](https://github.com/rpmessner/docket/blob/f059d090d8fb5549e3775f851e56c7e9260eb1e2/docket-boo.19/extras/build-after-map-tile.png?raw=true).

Known, not from this change: the issue-chat notice clips at 410 px on both builds.

- New window test (`input_tests/finished.rs`): Confirm's right edge and top match Close epic's. It failed on the old layout and passes on the fix.
- `scripts/gate.sh` on Rust 1.101.0 stops at Clippy with the same findings as clean main 404e9d7f (fixed separately by docket-cc1). The rest passed separately: no-desktop build, 2,803 Rust tests, `cargo deny`, lint floor, text guard, 116 script tests, 35 Mac checks (one skipped), `docket check`.

## Merge Danger

**Door:** two-way. Layout of one row; no records change.

**Blast Radius:** small. The Finished row on Graph and the shared epic confirmation.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
