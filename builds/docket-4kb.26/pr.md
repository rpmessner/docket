## Summary

Tickets: docket-4kb.26

Design: docket-4kb.26 docket-q-df4b3ef4d513867e 65485c206b9914c7630de0228f2945ec46ba385c035191413eb46e5ae72bce5d Cursor only

Visual change: docket-4kb.26/divider-hover-1198: nothing is painted on the divider under the pointer; before, a line in the accent colour.

Visual change: docket-4kb.26/divider-drag-1198: nothing is painted while dragging and no frame stays after a click or drag; before, a bright bar with a frame.

The divider between the two panes no longer lights up. You said: "not a big fan of the way the center draggable section highlights when you drag it; i think just the cursor change is enough, herdr doesn't have anything like this". You picked Cursor only.

```diff
 divider between the panes (crates/docket-window/src/divider.rs)
-  pointer over it: a line in the accent colour
-  dragging: a line in the foreground colour
-  after a click or drag: the focus frame stays around it
+  pointer over it or dragging: nothing painted; the cursor is the resize arrows
+  the focus frame shows only when you reach it by keyboard (F6 or Tab)
   unchanged: the 8 px grab area, the drag, Escape to cancel, arrow keys, the saved width, double-click to reset
```

The hover state and its listener are removed, since nothing reads them now.

## Try it

After this is installed: move the pointer over the gap between the panes and drag it. Only the cursor changes. Then press F6: the frame appears on the divider, and Left and Right move it.

## Evidence


Captured: d1c1155c49ed68a4dcca486a524774f3ad2ed122 36401302ddb02201fbf4fc46b366b352942fb675

Offscreen renders at 1198 with made-up tickets. The pointer does not appear in an offscreen render; a test checks the cursor instead. The drag pair is the frame the tests saw mid-drag.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.26/divider-hover-1198 | ![before](https://github.com/rpmessner/docket/blob/ee99a0992c7f9e24e48c280999eacac16bd11235/docket-4kb.26/divider-hover-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ee99a0992c7f9e24e48c280999eacac16bd11235/docket-4kb.26/divider-hover-1198/built-after.png?raw=true) |
| docket-4kb.26/divider-drag-1198 | ![before](https://github.com/rpmessner/docket/blob/ee99a0992c7f9e24e48c280999eacac16bd11235/docket-4kb.26/divider-drag-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ee99a0992c7f9e24e48c280999eacac16bd11235/docket-4kb.26/divider-drag-1198/built-after.png?raw=true) |

- **Before**, four new tests on the unchanged code failed: accent on hover, foreground on click, mid-drag and on release. **After:** all 21 divider tests pass.
- The tests sample every pixel across the gap, ask the toolkit for the cursor on hover and mid-drag (column resize both times), and check F6, Tab away and back, both arrow keys, Escape, and that a saved width survives a restart.
- `scripts/gate.sh` exited 0 (576 window tests).

**Different from the picture:** nothing in the divider. The built captures use a sparser made-up project than the mockups.

**Not verified:** not tried in your real window, so the real cursor has not been seen by eye.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

One element. The risk is losing sight of where to grab: the cursor is now the only pointer cue.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
