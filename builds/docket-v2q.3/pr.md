## Summary

Tickets: docket-v2q.3

Design: Specified: the owner described the look

On another machine's tab the timers no longer move anything. The owner saw the screen reflow on my_mac; the build found three causes and fixed each:

```text
connected   "read 9s ago" pill grew leftward, pushing the project name   -> pill hugs its text, right edge fixed by Refresh, spare width outside it
footer      coordinator and candidate ages moved Resume / Use this one,  -> labels measured with real names and a wide sample age;
            and near a wrap width the footer grew 16 px                     "3 running · repo 3/6" fits at 658
offline     at 658 the notice wrapped between 9s and 10s (+20 px)         -> space reserved; elapsed phrases never break
```

Visual change: docket-v2q.3/connected-go-658-9s: far Work approvals at go px, 658 after reading: header, pill and footer actions in the same place as at every other age
Visual change: docket-v2q.3/connected-go-658-1h: far Work approvals at go px, 658 after reading: header, pill and footer actions in the same place as at every other age
Visual change: docket-v2q.3/connected-board-820-9s: far Board at board px, 820 after reading: header, pill and footer actions in the same place as at every other age
Visual change: docket-v2q.3/connected-board-820-1h: far Board at board px, 820 after reading: header, pill and footer actions in the same place as at every other age
Visual change: docket-v2q.3/connected-go-880-9s: far Work approvals at go px, 880 after reading: header, pill and footer actions in the same place as at every other age
Visual change: docket-v2q.3/connected-go-880-1h: far Work approvals at go px, 880 after reading: header, pill and footer actions in the same place as at every other age
Visual change: docket-v2q.3/connected-board-1198-9s: far Board at board px, 1198 after reading: header, pill and footer actions in the same place as at every other age
Visual change: docket-v2q.3/connected-board-1198-1h: far Board at board px, 1198 after reading: header, pill and footer actions in the same place as at every other age

## Evidence

Captured: 8231333585d7a0eda8b82ee639f8e8f96e7611d2 08d2309a403a31f97f14f5b44fdb1a5a71c00d30

- `connected-bounds.csv` in the build: x, y, width and height of every strip and footer element across 336 connected frames (eight clock values from 1s to 10h, widths 658 to 1728). Before, the pill moved up to 32 px and footer actions up to 54 px; after, every position holds at every age.
- A window test advances a fake clock through 0s, 9s, 10s, 59s, 1m, 10m, 1h and 1 week and checks the strip and the first element below it stay put; offline at 658 is 68 / 171 throughout.
- `scripts/gate.sh` exited 0.
- Not verified: native macOS font metrics; the owner's check is watching the desktop's docket on my_mac for a minute.

## Merge Danger

**Door:** two-way

**Blast Radius:** far header and footer

🤖 Generated with [Claude Code](https://claude.com/claude-code)
