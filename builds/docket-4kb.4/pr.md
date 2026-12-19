## Summary

Tickets: docket-4kb.4

Design: docket-4kb.4 docket-q-9ad527596d7b1a38 68f306f1f4089c7acad6a96b136c9165baa49a00f9aa92003bcd23e07c95ab2f State lanes

Visual change: docket-4kb.4/board-658: narrow Board: three lanes, Blocked, Ready and Building, each with its colour and count; compact cards with number, approved sign, title and what blocks or is unblocked.

Visual change: docket-4kb.4/board-1198: the same in the wide split.

The Board is three lanes by state. You said "the board and timeline tabs could use a redesign"; this builds your pick, "State lanes".

```diff
 Board, tickets of several epics
-  one band per epic, each with its own row of cards
+  three lanes: Blocked (red), Ready (green), Building (amber), each with its count
+  a card: number, approved sign, title, "blocked by docket-…" or "unblocks N"
+  the active epics' links to the Graph, with progress, below the finished summary
 Board, one epic focused
   its clickable progress header stays above the lanes
 opening the Board with six epics
   still the epic map; tiles keep their counts
```

A screenful now shows 17 complete tickets where it showed 6 at 658, and 19 where it showed 16 at 1198.

## Try it

After this is installed: Tickets → Board, then a tile on the epic map, or "All" rows. Tickets sit in three coloured lanes; click a card to open it.

## Evidence

Captured: 54801811124c59f3cb0c927a8e9f59c67fc37d3b dab80fae5ac7b55951d81e08312b694b86f0bea8

Offscreen renders of the whole window with thirty made-up tickets in six epics.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.4/board-658 | ![before](https://github.com/rpmessner/docket/blob/1ac6cd26722300242118e9d7f99398067b145d5f/docket-4kb.4/board-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1ac6cd26722300242118e9d7f99398067b145d5f/docket-4kb.4/board-658/built-after.png?raw=true) |
| docket-4kb.4/board-1198 | ![before](https://github.com/rpmessner/docket/blob/1ac6cd26722300242118e9d7f99398067b145d5f/docket-4kb.4/board-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1ac6cd26722300242118e9d7f99398067b145d5f/docket-4kb.4/board-1198/built-after.png?raw=true) |

- Tests with thirty tickets in six epics: every ticket is in exactly one lane; lane counts match; Blocked only, Show Done and Epic map still work; a card opens its ticket; keyboard movement between cards; the Graph's behaviour is unchanged.
- `scripts/gate.sh` exited 0.

**Different from the picture you picked:**
- The picture leaves out the active epics' names, which today link to the Graph and carry progress. They are kept, below the finished summary; at 658 that is below the first screenful.
- Epics on the map are in the project's usual order, not the mockup's, so the second tall tile sits higher.
- Cards keep the existing 3 px coloured edge (the mockup had 2 px), and the finished summary keeps its existing continuous progress bar.

**Not verified:** not tried in your real window.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

The Board's layout, and a Board-only variant of the shared ticket-number control. The List, Graph and ticket reader are covered by their existing tests.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
