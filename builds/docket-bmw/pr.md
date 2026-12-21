## Summary

Tickets: docket-bmw

Design: docket-bmw docket-q-6966f188c8d74d7f 6751eb95d47a431fe16abf83f222693af78877c7263135e628c35717e66f0601 Summary

Visual change: docket-bmw/passed-658: narrow, all six changes passed: one line, "Design evidence ready · 6 changes · 12 pictures", with "Show changes".

Visual change: docket-bmw/passed-1198: the same in the wide split.

Visual change: docket-bmw/problem-658: narrow, two changes need fixes: the problems first, then only those two changes in a grid with fixed tick columns, and "Show 4 passed changes".

Visual change: docket-bmw/problem-1198: the same in the wide split.

A pull request card's design checklist is short when everything passed, and one consistent grid when it is shown. You reported: "the pull request card can get really long and the checklist thing seems to not be consistent, sometimes the checklist is inline sometimes its on a new line". This builds your pick, "Summary".

```diff
 the design checklist on a pull request card
-  every change as its own row, always, each repeating "✓ Visual change ✓ Before ✓ After"
-  ticks beside the name when the description is short, on a new line under it when it is long
-  descriptions squeezed into a 320 px column
 everything passed
+  one line: "Design evidence ready · 6 changes · 12 pictures" and "Show changes" (closed)
 something needs a fix
+  "Not ready · 2 of 6 changes need fixes", the missing or failed pictures with their reasons (as before, with Retry where it helps)
+  the changes that need fixes, then "Show 4 passed changes" (closed)
 the list, wherever it is shown
+  headings Visual, Before, After once; ticks in the same three columns on every row
+  name and description use the card's full width
+  green tick passed, amber box missing, red cross must be replaced
```

Opening "Show changes" is remembered per pull request while the window is open. The compact rows under All projects show the same summary line. What is checked, and when Approve and Send back are offered, are unchanged.

## Try it

After this is installed: Decisions → Pull requests. A pull request whose design checks all pass shows one green line; press Show changes and the grid opens with the ticks lined up; refresh and it stays open.

## Evidence

Captured: 79efb64868cffbc20651bf92ee64df5141b16d8d ca9fece4e4ddaddadd2056fe1fedf10619c2b48d

Offscreen renders of the whole window with a made-up pull request of six changes.

| Change | Before | After |
| --- | --- | --- |
| docket-bmw/passed-658 | ![before](https://github.com/rpmessner/docket/blob/a06942b5984c60492e77ab40ec85431603ac39e6/docket-bmw/passed-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a06942b5984c60492e77ab40ec85431603ac39e6/docket-bmw/passed-658/built-after.png?raw=true) |
| docket-bmw/passed-1198 | ![before](https://github.com/rpmessner/docket/blob/a06942b5984c60492e77ab40ec85431603ac39e6/docket-bmw/passed-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a06942b5984c60492e77ab40ec85431603ac39e6/docket-bmw/passed-1198/built-after.png?raw=true) |
| docket-bmw/problem-658 | ![before](https://github.com/rpmessner/docket/blob/a06942b5984c60492e77ab40ec85431603ac39e6/docket-bmw/problem-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a06942b5984c60492e77ab40ec85431603ac39e6/docket-bmw/problem-658/built-after.png?raw=true) |
| docket-bmw/problem-1198 | ![before](https://github.com/rpmessner/docket/blob/a06942b5984c60492e77ab40ec85431603ac39e6/docket-bmw/problem-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a06942b5984c60492e77ab40ec85431603ac39e6/docket-bmw/problem-1198/built-after.png?raw=true) |

- The after pictures match the pictures you picked pixel for pixel in the card area.
- Tests at both widths: the counts; the disclosure by click, Enter and Space; it stays as set across a refresh and is separate per pull request; every tick sits under its heading on every row; no text crosses its row or enters a tick column; changes needing fixes come first; Retry on a failed download still works.
- `scripts/gate.sh` exited 0.

**Different from the picture you picked:** the pictures are taller than the mockups, so there is more empty window below the card. When open, the control reads "Hide".

**Not verified:** no real GitHub traffic and not tried in your real window. The pull request card for the other machine is unchanged: it receives no checklist data from that machine, so it cannot show a truthful count.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The design checklist on local pull request cards and rows.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
