## Summary

Tickets: docket-qy5

Design: docket-qy5 docket-q-4a1f98a30ee34662 7db169982287cde4ca9ad66c0aacd8bcfafab7dae8599e0bf5c552148409f020 Checkbox

Visual change: docket-qy5/compact: narrow: each open step starts with a checkbox in its own column; the lines under a step line up with its text; "Cannot do" in the finished list is red.

Visual change: docket-qy5/wide: the same in the wide split, including the step with several actions, which had no mark before.

The empty square in front of an open step, which you took for a missing icon, is now a real checkbox. This builds your pick, "Checkbox".

```diff
 an open step in Your steps
-  a small empty square that does nothing (and no mark at all on a step with several actions)
+  a checkbox on every open step, one per step
+  click it, or press Space or Enter while it has focus: the step is marked done, exactly as the Done button does
+  (same record, same receipt, same refusal while you are typing a result or a save is running)
+  Tab reaches it: checkbox, then that step's buttons, then the next step, in the narrow layout too
 finished steps
   Done keeps its tick and cannot be clicked
-  "Cannot do" in the same colour as "Done"
+  "Cannot do" in red
```

Add result, Cannot do and Done are unchanged and stay where they were. A finished step cannot be un-ticked.

## Try it

After this is installed: Decisions → Your steps. Each open step starts with a box; point at it and it fills slightly, Tab to it and it gets a blue ring. Do not click one to test it unless the step really is done: it marks the step done at once, as Done does.

## Evidence

Captured: 622805f2236d38a598f8c36bcf433ea7d2277228 36f4a6cdb1eb0303eea200a73506457463ea3a6a

Offscreen renders of the whole window with made-up steps.

| Change | Before | After |
| --- | --- | --- |
| docket-qy5/compact | ![before](https://github.com/rpmessner/docket/blob/b506289d240efb8bdd78e7f8319d8c19b06be7d5/docket-qy5/compact/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b506289d240efb8bdd78e7f8319d8c19b06be7d5/docket-qy5/compact/built-after.png?raw=true) |
| docket-qy5/wide | ![before](https://github.com/rpmessner/docket/blob/b506289d240efb8bdd78e7f8319d8c19b06be7d5/docket-qy5/wide/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b506289d240efb8bdd78e7f8319d8c19b06be7d5/docket-qy5/wide/built-after.png?raw=true) |

- Tests at both widths: the box is drawn at rest, hovered and focused (pixels read back from the live test window); click, Space and Enter store Done with no result; Tab order; the step with several actions; no effect while editing a result; the finished list; Tab on Work approvals unchanged.
- `scripts/gate.sh` exited 0.

**Different from the picture you picked:** the pictures show the whole window, not a cropped panel, with the fixture's own steps (the "Agent's next step" and "Expect" lines a real step has). The box is 18 px in a 26 px click area. Buttons also show a border when reached by Tab.

**Not verified:** not tried in your real window. One addition outside the steps screen: the platform crate gained a small function that reads back a frame from a test window, used only by tests.

**Left as it is, on purpose:** the two kinds of step card still differ in two ways that were there before: the buttons sit on the right as "Add result, Cannot do, Done" on a plain step and on the left as "Done, Add result, Cannot do" on a step with several actions; and one says "Agent's next step:" where the other says "Agent next:". You have been asked which way to make them match.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Your steps. A mis-click on a box marks a step done; "Show done" still lists it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
