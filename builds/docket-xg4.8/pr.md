## Summary

Tickets: docket-xg4.8
Design: docket-xg4.8 docket-q-d14b70bdaa8d4730 8b15067963215aa81d9077279e640bac869a7a6219164f1191ca04f33ce69594 All four
Visual change: docket-xg4.8/graph-1198-split-dark: the Graph toolbar shows all four statuses as icon and count, in Board order (Blocked, Ready, Building, Done); pills only above zero, zero and Done muted.
Visual change: docket-xg4.8/graph-1198-split-light: the same toolbar counts in light.
Visual change: docket-xg4.8/graph-658-dark: the same compact counts in a 658px window, dark.
Visual change: docket-xg4.8/graph-658-light: the same compact counts in a 658px window, light.

The owner's pick, All four.

```diff
 graph/breadcrumb.rs  counts()
-  Blocked (n)  Ready (n)  Building (n)          words, no Done
+  ⊘ 3  ○ 1  ◔ 0  • 1                            below 900px: icon + bare count
+  Blocked (3)  Ready (1)  Building (0)  Done (1)  900px and wider: words kept, muted Done
+  tinted pill only when count > 0 and the status is open; zero and Done are muted text
 epic jump menu rows: same counts(), same form
 Ready mark: the shared ring (state_mark_sized), as in List
```

## Evidence

Captured: 453743d6434c5a369d2aeb4b9cf9c73bd67c987b 58efbac3f80ab428cd13a3d5a086707a96d711f1

Whole-window renders, made-up epic (3 Blocked, 1 Ready, 0 Building, 1 Done). The approved pictures used a different made-up epic, so the counts differ but the layout and treatment match.

- `graph_counts_follow_board_order_with_done`, at 658 and 1198: the four chips run left to right in Board order and stay inside the toolbar.
- Full gate recorded with closeout at the head.

## Not pictured, follows the pick

The wide form (900px and up) keeps the words and adds a muted Done; the epic jump menu uses the same counts. The owner's pick covered these by name but not in a picture.

| Case | Before | After |
| --- | --- | --- |
| Graph toolbar at 1400px | ![](https://github.com/rpmessner/docket/blob/cdabd52aeec1fb09b74fa86f16d4918af734e7c6/docket-xg4.8/not-pictured/before-graph-1400-dark.png?raw=true) | ![](https://github.com/rpmessner/docket/blob/cdabd52aeec1fb09b74fa86f16d4918af734e7c6/docket-xg4.8/not-pictured/after-graph-1400-dark.png?raw=true) |
| Epic jump menu | ![](https://github.com/rpmessner/docket/blob/cdabd52aeec1fb09b74fa86f16d4918af734e7c6/docket-xg4.8/not-pictured/before-jump-menu-1400-dark.png?raw=true) | ![](https://github.com/rpmessner/docket/blob/cdabd52aeec1fb09b74fa86f16d4918af734e7c6/docket-xg4.8/not-pictured/after-jump-menu-1400-dark.png?raw=true) |

## Merge Danger

**Door:** two-way

**Blast Radius:** Graph toolbar

🤖 Generated with [Claude Code](https://claude.com/claude-code)
