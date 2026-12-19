## Summary

Tickets: docket-4kb.18

Design: docket-4kb.18 docket-q-68fc435f13d05db7 457a920c99b70e5fe65f29b8bf7fa1b3421227487bb2046ae07c677e0fee1983 Dock

Visual change: docket-4kb.18/viewer-658: narrow window with a picture open: the picture fills the panel; its name and all controls are in one dock at the bottom.

Visual change: docket-4kb.18/viewer-1198: wide split with a picture open in the Decisions panel: the same dock under the picture.

The picture, comparison and document viewers are your pick, "Dock". You said: "the header on the picture viewer could use some love".

```diff
 viewers (picture, before/after comparison, document)
-  a header of loose text buttons above the picture
+  the picture or document fills the panel; one dock at the bottom holds everything
+  dock: name on top; previous / "2 of 3" / next; zoom out, fit, zoom in; open outside; close. Kit icon buttons with tooltips
+  comparison adds Single / Paired and Before / After as segmented choices in the same dock
+  document viewer: the same bar, and keyboard focus returns to where you opened it from
```

Keys are unchanged (arrows, Escape, the zoom keys).

**Where the Before / After grid went.** Nothing removed it. The grid on a design question's card needs each picture filed with a named side (before or after) per change. Several of my questions on 2026-12-15 were filed as plain lists of pictures, and a plain list is shown one at a time. Questions filed with named sides since then show the grid, and the viewer pairs them. A pull request shows pairs when its table has a Before and an After picture per row.

## Try it

After this is installed: open any picture from a question or a pull request. The controls are in one bar under it. On a pull request with before and after pictures, switch Single / Paired in that bar.

## Evidence

Captured: 1ac434d970db6621fd9838393bb47fb98e8b1997 0761559ce01eac817976150610a19a8968d1a38a

Offscreen renders of the whole window with made-up charts and a made-up document.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.18/viewer-658 | ![before](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.18/viewer-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.18/viewer-658/built-after.png?raw=true) |
| docket-4kb.18/viewer-1198 | ![before](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.18/viewer-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.18/viewer-1198/built-after.png?raw=true) |

The comparison and document viewers after the change, narrow then wide:

![compare](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.18/viewer-658/built-after-compare.png?raw=true) ![compare](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.18/viewer-1198/built-after-compare.png?raw=true)

![document](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.18/viewer-658/built-after-document.png?raw=true) ![document](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.18/viewer-1198/built-after-document.png?raw=true)

- Tests: every dock control does what the old header control did; a 160-character file name ends in an ellipsis and never pushes a control out at 658; Tab order follows the dock; closing a document returns keyboard focus to the ticket or list it was opened from, including with the new ticket reader from pull request 238.
- `scripts/gate.sh` exited 0 (538 window tests).

**Different from the picture you picked:** the window's panels, merged since the mockup, inset the dock by the frame. The design-question viewer, which was not pictured, gets the same dock with a choice of option added.

**Not verified:** not tried in your real window or with a real pull request's pictures.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

All three viewers, and one change to the window's key handling for an open document (`reader_keys`), composed with the ticket reader's change and covered by a test for each.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
