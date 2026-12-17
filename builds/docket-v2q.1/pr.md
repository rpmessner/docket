## Summary

Tickets: docket-v2q.1

Design: Specified: the owner described the look

The far tab restyle (pull request 297) used Local's Board only when a far project had three or more epics; below that it fell back to the old far screen with a search box and "No tickets on this board on work_mac". Now a far project shows exactly what Local shows for the same data: one or two epic tiles, tasks under No epic, or Local's empty state.

```diff
 far Board
-  epic_board(): None unless >= 3 epic tiles  ->  old results list, search box, old empty line
+  same overview choice as Local for any count, including none
```

Visual change: docket-v2q.1/far-board-0-658: far Board with no epics (tasks only): the shared overview with tasks under No epic, as Local at 658
Visual change: docket-v2q.1/far-board-0-1198: far Board with no epics (tasks only): the shared overview with tasks under No epic, as Local at 1198
Visual change: docket-v2q.1/far-board-1-658: far Board with one epic: the shared overview with one tile, as Local at 658
Visual change: docket-v2q.1/far-board-1-1198: far Board with one epic: the shared overview with one tile, as Local at 1198
Visual change: docket-v2q.1/far-board-2-658: far Board with two epics: the shared overview, as Local at 658
Visual change: docket-v2q.1/far-board-2-1198: far Board with two epics: the shared overview, as Local at 1198
Visual change: docket-v2q.1/far-board-empty-658: far Board with no open work: zero-count lane headings, filters and "No open work.", as Local, no search box at 658
Visual change: docket-v2q.1/far-board-empty-1198: far Board with no open work: zero-count lane headings, filters and "No open work.", as Local, no search box at 1198

## Evidence

Captured: 8231333585d7a0eda8b82ee639f8e8f96e7611d2 035a02b5d4e312dd4367ebe8b3b426f0e3dd16dd

- Each change has today's far Board, the new far Board and Local with the same made-up data (Local as the extra picture). All eight new far Board areas match Local byte for byte; every before differs. The far window sits 32 px lower for the "Actions apply to work_mac only." line.
- Test-first: the empty 658 case failed with Search tickets visible; it passes now, with List and All projects checks kept.
- `scripts/gate.sh` exited 0 (632 window tests).

## Merge Danger

**Door:** two-way

**Blast Radius:** far Board

The Board tiles change (docket-q2i) also touches the No epic area; whichever merges second rechecks it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
