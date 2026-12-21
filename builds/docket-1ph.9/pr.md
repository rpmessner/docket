## Summary

Tickets: docket-1ph.9
Design: docket-1ph.9 docket-q-03f70380469eeb4e bf63aa1d8119d73fe45960a10272959d37acb40cdd5e74bcc8993e92a944f6d6 Queue and item tabs
Visual change: docket-1ph.9/review-desk: the Review desk loses its row of queue tabs. A plain heading with a Queues menu replaces it, and opening a row shows two tabs: the queue and that item.

The Review desk no longer stacks a second tab bar under the window's own.

```diff
 Review desk (split view, 1198)
-  tabs: Needs you 7 | Results 1 | Messages ...
+  heading "Review desk", "1 unread" beneath it
+  Queues menu (counts per queue)   History
+  no tabs until a row is opened
+  row opened -> two tabs: "All decisions · 11" | the item's title
+    choosing another row replaces the item tab
+    Left and Right switch between the two; a long title ends in an ellipsis
+  Results: a button above the queue, its own page with Back

 Review desk (narrow, 658)
   Tickets | Decisions stay the only tabs
+  an opened item has Back; "Resume: <title>" above the queue reopens it with its draft
```

The readers (question, pull request, step, results) are unchanged and still own every write. Outside the Review desk modules the only product change is routing in `crates/docket-window/src/view/panes.rs::decision_body`. No lint exceptions, no protected files.

Fixed on the way, found by input replay: at narrow width Back lost focus during repaint, so Return did not reopen the row.

## Try it

After this is installed: at full width open any question in the Review desk. Two tabs appear; Left and Right switch between the queue and the question. Type a draft, narrow the window, press Back, then "Resume". Your draft is still there, and Tickets and Decisions are the only tabs.

## Evidence

Captured: ebdd0daba673438d93aeee15b92ad090c3724963 61fe8d8996cd7d514b0d0556ae01b88a7103d3fb

- **Before:** `split_review_desk_has_tabs_only_when_there_is_an_open_item` fails on the old `tab Needs you 7`.
  **After:** it passes, with 34 focused Review desk, Results and input tests: mouse and keyboard routing, choosing another item, title reveal on focus and hover, counts per queue, History, Results comments, a draft surviving resize, a successful save, and a stale save that is refused with the draft kept.
- Against the approved sheet, the Queue and Pull request tiles match pixel for pixel inside the desk at both widths. The differences are generated question IDs, Results finish times, and the footer from pull request 496 outside the desk.
- Pictures are native captures of made-up projects in a private headless session; the sheet shows the 407 px sidebar of the 1198 dark window above the 658 light window, Queue, Question, Pull request and Results left to right.
- Gate: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0 at 61fe8d89 on base ebdd0dab.

Not verified: screen readers and forced-colour modes; macOS; live GitHub and Herdr delivery (fixtures only).

## Merge Danger

**Door:** two-way

**Blast Radius:** review-desk

Every decision the owner answers goes through this pane. The risk that matters is a draft saved to the wrong item after switching; the replay tests cover switching, resize and a concurrent answer. docket-2tn and docket-xg4.35 were built on the old desk and are redone after this.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
