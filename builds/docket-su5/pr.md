## Summary

Tickets: docket-su5

Design: docket-su5 docket-q-749b78c269124768 e473957349ae9b01cbc7a04e23dab83f85dbcccc9257f4e62a87e5b011d3ad29 Same tabs

Visual change: docket-su5/questions: wide split, Questions selected: the Decisions tabs are drawn like Board, List and Graph, with the selected tab joined to the pane.

Visual change: docket-su5/steps: wide split, Your steps selected, long project name: the coordinator button keeps the word Coordinator and shortens the name in the middle.

Visual change: docket-su5/pulls: wide split, Pull requests selected.

Visual change: docket-su5/work: wide split, Work approvals selected.

Visual change: docket-su5/answered: wide split, Answered selected.

Visual change: docket-su5/narrow: narrow window: all five tabs fit; the coordinator button shows its whole label inside the bar.

Visual change: docket-su5/history: narrow window, Answered selected, long project name in the button.

The Decisions tabs now look like the ticket tabs on the left, and the coordinator button in the bottom bar is no longer cut off. This builds your pick, "Same tabs". You reported both: "these tabs should change too, and the coordinator button doesn't fit".

```diff
 Decisions tab row
-  five pills, 28 high, smaller than the ticket tabs
+  the same tab as Board / List / Graph: 35 high, same text size, selected tab joined to the pane
   counts stay in chips; order, names and behaviour unchanged
 bottom bar
-  "Coordinator: NAME" as tall as the bar; when space ran out the centred label lost both ends ("oordinator: docke")
+  a smaller button with side padding that never shrinks below its label
+  a long project name is shortened in the middle; the word Coordinator is never cut
```

At the default split fewer tabs fit than before (three, as in the picture you picked); the rest are behind the existing arrow, which shows how many waiting items are there.

## Try it

After this is installed: compare Questions with Board at any width. Narrow the window as far as it goes and check that "Coordinator:" stays whole.

## Evidence

Captured: e5417fd8dc2801c02d07eea6a92f67d3efe69fec febc7b10e61fd3ac7eae258debf16363e4269c85

Offscreen renders of the tab row and bottom bar with made-up counts; the rest of the window is cropped out. "Before" is the same data on the code before this change.

| Change | Before | After |
| --- | --- | --- |
| docket-su5/questions | ![before](https://github.com/rpmessner/docket/blob/bb550946f5d27c0f99dddc95ceea5d521a565e75/docket-su5/questions/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bb550946f5d27c0f99dddc95ceea5d521a565e75/docket-su5/questions/built-after.png?raw=true) |
| docket-su5/steps | ![before](https://github.com/rpmessner/docket/blob/bb550946f5d27c0f99dddc95ceea5d521a565e75/docket-su5/steps/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bb550946f5d27c0f99dddc95ceea5d521a565e75/docket-su5/steps/built-after.png?raw=true) |
| docket-su5/pulls | ![before](https://github.com/rpmessner/docket/blob/bb550946f5d27c0f99dddc95ceea5d521a565e75/docket-su5/pulls/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bb550946f5d27c0f99dddc95ceea5d521a565e75/docket-su5/pulls/built-after.png?raw=true) |
| docket-su5/work | ![before](https://github.com/rpmessner/docket/blob/bb550946f5d27c0f99dddc95ceea5d521a565e75/docket-su5/work/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bb550946f5d27c0f99dddc95ceea5d521a565e75/docket-su5/work/built-after.png?raw=true) |
| docket-su5/answered | ![before](https://github.com/rpmessner/docket/blob/bb550946f5d27c0f99dddc95ceea5d521a565e75/docket-su5/answered/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bb550946f5d27c0f99dddc95ceea5d521a565e75/docket-su5/answered/built-after.png?raw=true) |
| docket-su5/narrow | ![before](https://github.com/rpmessner/docket/blob/bb550946f5d27c0f99dddc95ceea5d521a565e75/docket-su5/narrow/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bb550946f5d27c0f99dddc95ceea5d521a565e75/docket-su5/narrow/built-after.png?raw=true) |
| docket-su5/history | ![before](https://github.com/rpmessner/docket/blob/bb550946f5d27c0f99dddc95ceea5d521a565e75/docket-su5/history/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bb550946f5d27c0f99dddc95ceea5d521a565e75/docket-su5/history/built-after.png?raw=true) |

- Tests measure the selected Decisions tab against the ticket tab (height, text size, colour, bottom edge) at both widths, and check that the button label and the word Coordinator lie inside the bar at 240, 260, 280, 658 and 1198 wide with a short and a long name.
- `scripts/gate.sh` exited 0 at the code of this head (the last commit adds only the briefs, reports and ticket record).

**Different from the picture you picked:** the Pull requests count shows "9+" where the mockup showed "12" (the existing cap, kept on purpose), and the long name shortens as "form-engi…und" rather than "form-en…ground".

**Not verified:** not tried in your real window. The pictures were rendered before the last merge of the integration branch and not re-rendered. I could reproduce the cut-off button only by narrowing the window, so I cannot say this was the exact condition on your screen; the button now cannot shrink below its label at any width.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The Decisions tab row and the bottom bar. Fewer Decisions tabs fit at the default split than before.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
