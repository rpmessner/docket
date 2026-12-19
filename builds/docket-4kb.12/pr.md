## Summary

Tickets: docket-4kb.12

Design: docket-4kb.12 docket-q-88f14855264c60f3 ed1fbbc2fe043d29211f5d61ea7d3258a895a32bae614ee465a8d203f9b3cdae Panels, inset

Visual change: docket-4kb.12/panes-658: narrow window: one rounded, bordered panel around both tab rows and the view; the top bar and footer are panels with quiet borders.

Visual change: docket-4kb.12/panes-1198: wide window: the ticket side and the Decisions side are separate panels with a gap between them; the active side has the blue border.

The window is framed like Herdr: rounded, bordered panels on a darker background. You said: "let's also steal the way herdr is handling its sidebar and content windows"; this builds your pick, "Panels, inset".

```diff
 window
-  flat top bar, two sides divided by a hairline, flat footer
+  top bar, ticket side, Decisions side and footer are each a rounded panel (9 px corners, 1 px border, 6 px inset)
+  an 8 px gap between the two sides; dragging the gap resizes, as the hairline did
+  the active side has the blue border; it moves when you switch sides or open a ticket on the right
 widths
-  each view measured itself from the pane's outer width
+  one inner width per pane, used by every view (List, Board, Graph, Timeline, Decisions strip, cards, reader)
```

Each side loses 11 to 14 px of width and the window's content about 26 px of height to the frame.

## Try it

After this is installed: the window opens as four panels. Click in the Decisions side: its border turns blue and the ticket side's goes grey. Drag the gap between them to resize.

## Evidence

Captured: 3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c 03184972967f08e1f7f6f4c88d7d39af46e0259b

Offscreen renders of the whole window with thirty-six made-up tickets. The after pictures are 26 px taller so the same rows are visible.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.12/panes-658 | ![before](https://github.com/rpmessner/docket/blob/6c0f0827d4250fd3cce552e2258d73cbbbde8d88/docket-4kb.12/panes-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/6c0f0827d4250fd3cce552e2258d73cbbbde8d88/docket-4kb.12/panes-658/built-after.png?raw=true) |
| docket-4kb.12/panes-1198 | ![before](https://github.com/rpmessner/docket/blob/6c0f0827d4250fd3cce552e2258d73cbbbde8d88/docket-4kb.12/panes-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/6c0f0827d4250fd3cce552e2258d73cbbbde8d88/docket-4kb.12/panes-1198/built-after.png?raw=true) |

- Tests: the gap is the drag target and keeps drag, keyboard resize, double-click reset and the remembered share; the blue border follows the active side, including a ticket opened on the right; List, pull request title and Timeline measured at 520, 658, 1198 and both split extremes with 160-character titles: nothing crosses its slot.
- A pull request title that overran its slot by under a pixel at the narrowest split, before this change, now fits.
- `scripts/gate.sh` exited 0 (503 window tests).

**Different from the picture you picked:** only what merged since the mockup: the List's Status and Sort by are the Rail kit's joined segments, so the rows start 8 px lower. The panels, borders and gap match.

**Expectations that moved, not behaviour:** tests that asserted absolute positions shift by the frame (for example List text from x=50 to 57). No interaction check was removed.

**Not verified:** not tried in your real window. Keyboard focus inside a pane and the active side are tracked as today; the border shows the active side.

## Merge Danger

**Door:** two-way

**Blast Radius:** large

Every view's width now comes from the pane's inner width, so any view could clip or wrap differently at a narrow size; the narrow and overflow tests cover the List, Board, Graph, Timeline, Decisions strip, cards and reader. The look-pass builds still running (reader, Work approvals, approval buttons, Graph controls) will merge this before they publish.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
