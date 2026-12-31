# Do first on a ticket: choose A or B

**A. Order in the footer.** A separate First row keeps the ticket’s place, Move earlier, Move later and Not first visible.

**B. Order from the position.** A `First: 2 of 3` control opens a short cross-project preview with the same actions. The current ticket is highlighted between its neighbors.

**Pick B.** You can see the ticket’s place without giving up a row of the reader, then see which work it would move past before changing the order. Pick A if you expect to reorder often and would rather skip the extra click.

## Before and after

Look at the bottom of the ticket reader on the right. The baseline is main at the start of the round (`72ff588a`, including Pause and Resume). Every frame is an uncropped 1600 × 900 light-theme capture from private Sway with made-up projects.

| Change | Before | A: footer row | B: position control |
| --- | --- | --- | --- |
| `docket-8xg.2/do-first`: Add Do first to an approved ticket. It can still be blocked. | [Approved ticket](design/before-approved.png) | [Do first](design/A-approved.png) | [Do first](design/B-approved.png) |
| `docket-8xg.2/lane-order`: Show the ticket’s cross-project position and how to move it. | [No position or order controls](design/before-approved.png) | [Place and controls together](design/A-order.png) | [At rest](design/B-position.png) · [Open](design/B-order.png) |
| `docket-8xg.2/reorder-feedback`: Show the changed position and offer Undo. | [No position](design/before-approved.png) | [Moved earlier](design/A-moved.png) | [Moved earlier](design/B-moved.png) |
| `docket-8xg.2/not-first`: Remove the ticket from First, restore Do first and offer Undo. Approval stays. | [Approved ticket](design/before-approved.png) | [Removed](design/A-removed.png) | [Removed](design/B-removed.png) |
| `docket-8xg.2/approval`: Offer Do first in the menu before approval; adding it leaves approval undecided. | [Menu](design/before-unapproved-menu.png) · [Undecided](design/before-unapproved.png) | [Menu](design/A-unapproved-menu.png) · [Added](design/A-unapproved-added.png) | [Menu](design/B-unapproved-menu.png) · [Added](design/B-unapproved-added.png) |
| `docket-8xg.2/pause`: Say that Do first also resumes a directly paused ticket. Show the new place and offer Undo after the change. | [Paused ticket](design/before-paused.png) | [Paused](design/A-paused.png) · [Resumed and added](design/A-resumed.png) | [Paused](design/B-paused.png) · [Resumed and added](design/B-resumed.png) |

## Same in both options

- Do first adds the ticket at the end of First. Move earlier and Move later change one place at a time. The number is a place on the list, not a promise about which build starts next.
- The blocked timetable keeps its blocker visible: the accessible entrance map in another project. First carries that dependency into the start order without approving either ticket or taking away a project’s guaranteed slot. Approval, priority and project limits stay separate.
- For this slice, Do first sits beside the existing reader actions. The pictures retain Approval and Pause where they are today. `docket-euh.5` moves the secondary actions behind `⋯`. Epics use the same placement. The Triage page and Timeline are unchanged in this round.
- Pause removes the ticket from First when confirmed. Going the other way clears the ticket’s own pause. An epic’s pause can still cover its other children. Undo restores the prior position and, if changed, the prior pause. If a save fails, keep the old state and show “Couldn't save that. Nothing changed.” with Try again.

For B, keep the preview to the current ticket and its immediate neighbors, even on a long list. Escape should close it and return focus to the position control. For A, keep the label and reorder controls together when the footer wraps.

The prototype renders fixed scenes. The owner-only command, saved list, slot ordering, Pause writes, keyboard behavior and failure handling are for the implementation round.
