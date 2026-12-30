## Summary

Links and folds stop looking like buttons, as your pick A: arrows inline, and the fold arrow beside the epic name.

```diff
 Review desk
-  [History]  [Results · 1 ›]          boxed buttons
+   History ›   Results · 1 ›          links, aligned to the content edge
 Queue menu destinations
+   All decisions ›  Questions ›  …    forward arrows; the menu trigger keeps ⌄
 Results
-  [‹ All decisions]
+   ‹ All decisions
 Pull request
-  [Open on GitHub ↗]
+   Open on GitHub ↗                   PR actions stay buttons
 Backlog epic heading
-  Evening ferry timetable  [Show tickets]
+  › Evening ferry timetable           the whole heading folds; Enter opens, Space folds
 Board finished list
-  Show all ›
+  ⌄ Show all / ⌃ Show fewer
```

No destination, approval action, tab, filter or history behaviour changes. Bring back epic stays a button. The report lists every control screen by screen, saying what changed and why the rest stayed.

Tickets: docket-euh.2
Design: docket-euh.2 docket-q-9968adf1e5423571 53cc47db259406da7a5e40e53143a15fc9030aafc5ae3347962f38fc1105db51 A: inline arrows, fold arrow beside the name
Visual change: docket-euh.2/desk-links: History and Results drop their boxes and point forward
Visual change: docket-euh.2/queue-links: queue menu destinations gain forward arrows; the dropdown keeps its down arrow
Visual change: docket-euh.2/back-link: the Results return keeps its left arrow and drops the box
Visual change: docket-euh.2/browser-link: Open on GitHub keeps ↗ and drops the box
Visual change: docket-euh.2/backlog-fold: the whole Backlog heading folds, with the arrow beside the name
Visual change: docket-euh.2/show-more-fold: Show all and Show fewer use a down or up arrow

## Try it

Open Backlog with the Review desk visible. Click an epic's name to fold its group; with the heading focused, Enter reopens it and Space folds it again. Results lines up with All decisions below it. Click Results, then the left-arrow link to come back.

## Evidence

Captured: a395423dd399452f81d83648320fc44ebbbfc15a d1e850435b47591310a08f108ab0e29de339c483

All pictures are 1600 × 900 light-theme captures from a private Sway session with made-up harbour tickets and a fake forge. Both sides come from normal app builds; the footers are pixel-identical.

| Change | Before | After |
| --- | --- | --- |
| docket-euh.2/desk-links | ![before](https://github.com/rpmessner/docket/blob/b2e755d6449ba89dd339ba89cc7dbe0997c63cb9/docket-euh.2/desk-links/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b2e755d6449ba89dd339ba89cc7dbe0997c63cb9/docket-euh.2/desk-links/build-after.png?raw=true) |
| docket-euh.2/queue-links | ![before](https://github.com/rpmessner/docket/blob/b2e755d6449ba89dd339ba89cc7dbe0997c63cb9/docket-euh.2/queue-links/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b2e755d6449ba89dd339ba89cc7dbe0997c63cb9/docket-euh.2/queue-links/build-after.png?raw=true) |
| docket-euh.2/back-link | ![before](https://github.com/rpmessner/docket/blob/b2e755d6449ba89dd339ba89cc7dbe0997c63cb9/docket-euh.2/back-link/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b2e755d6449ba89dd339ba89cc7dbe0997c63cb9/docket-euh.2/back-link/build-after.png?raw=true) |
| docket-euh.2/browser-link | ![before](https://github.com/rpmessner/docket/blob/b2e755d6449ba89dd339ba89cc7dbe0997c63cb9/docket-euh.2/browser-link/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b2e755d6449ba89dd339ba89cc7dbe0997c63cb9/docket-euh.2/browser-link/build-after.png?raw=true) |
| docket-euh.2/backlog-fold | ![before](https://github.com/rpmessner/docket/blob/b2e755d6449ba89dd339ba89cc7dbe0997c63cb9/docket-euh.2/backlog-fold/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b2e755d6449ba89dd339ba89cc7dbe0997c63cb9/docket-euh.2/backlog-fold/build-after.png?raw=true) |
| docket-euh.2/show-more-fold | ![before](https://github.com/rpmessner/docket/blob/b2e755d6449ba89dd339ba89cc7dbe0997c63cb9/docket-euh.2/show-more-fold/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b2e755d6449ba89dd339ba89cc7dbe0997c63cb9/docket-euh.2/show-more-fold/build-after.png?raw=true) |

- On main, clicking an epic's title didn't fold it; the Backlog GPUI test failed there and passes here, along with the accessibility-tree and Results keyboard-return tests.
- A new layout test failed with Results 8 px right of All decisions, and passes at 658 px and 1600 px wide.
- A guard test plants a raw link, button, dropdown, tab and cursor-only control in the window source and is refused.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0; all 1,271 window tests passed.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

Navigation controls across the window change look; routes don't. Other window builds running now (Home, status column, approval menu, Do first) may conflict in shared control code.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
