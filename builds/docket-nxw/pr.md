## Summary

Every view lines up on the same left edge, and the Answered filters look and read like the filters everywhere else. From the outside design critique (point 11), re-checked first: it was partly out of date.

```diff
 left edge of project headers and rows (logical px)
-  Backlog 8 · Timeline 20 · Board, List, Graph 24
+  16 everywhere

 Answered filters
-  underlined tabs that looked like navigation:  No merges (1)  Choice  Confirm  Text  Merge  All
+  the same outlined pills as List and Graph:    No merges (1)  Multiple choice  Approvals  Written answers  Merge approvals  All
   the selected pill shows the count of matches; the tab keeps the total

 already consistent, unchanged: Board, List and the epic map already used the shared pill; Timeline and Backlog have no filters
```

What each filter selects and the keyboard shortcuts are unchanged.

## Try it

After the coordinator installs this: choose **All projects** and click through Board, List, Graph, Timeline and Backlog; the project names stay on one vertical line. Open **Answered**: six pills; click **Merge approvals**, then **All**; `/` still focuses search and Escape clears it.

## Evidence

- Rendered tests click each filter at 658 and 1198 and check the gutter in the grouped views.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

Made-up data, offscreen captures. Each image is before (left half) and after (right half), one row per view:

| Wide | Narrow |
| --- | --- |
| ![wide](https://github.com/rpmessner/docket/blob/5bc75d9d664ca143fb9958c4c184a894c8a07836/docket-nxw/compare-1198.png?raw=true) top right: the Answered filters become pills; down the left: headers move to one edge | ![narrow](https://github.com/rpmessner/docket/blob/5bc75d9d664ca143fb9958c4c184a894c8a07836/docket-nxw/compare-658.png?raw=true) |

**Not verified:**
- "No merges" is kept as a label; it is still docket's word, not yours. It is in the wording table that docket-akf.1 will put to the owner.
- At the wide split the six pills wrap to two lines.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Layout and labels only.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
