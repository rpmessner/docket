## Summary

Tickets: docket-6wr
Design: docket-6wr docket-q-238ab94e4228bfdc 0a32e73d44797dd5b0638bdaf9098109ff066f71335dc7decd5c8e5ae3f68220 Collapse to icon

Visual change: docket-6wr/bar-1198-dark: top bar Pairing button with its words, request open
Visual change: docket-6wr/bar-658-light: top bar Pairing button collapsed to its icon, request open

Pairing and unpairing screens for far approval, as approved:
- The seven sheet views follow the earlier pick, Centered sheet (docket-q-8eec9a59241cf01d).
- The top bar's Pairing button follows Collapse to icon. It shows its words when the bar has room, and collapses to the ⇆ icon once a project would wait behind "+N more".

```diff
 top bar (local screens)
   Local · machines · + · Pairing · requests │ All projects · project tabs · +N more · Projects
-                     Pairing reserved twice in the project budget (once in the machine row, once again)
+                     reserved once; words only when no project waits behind +N and the row has 32 px spare
+  tab order: Pairing first in the top bar group (tab_index -1); Add machine stays next to the project tabs
```

## Evidence

Captured: 793ad20291e89ba9098e58b966c2a83f140f1ef5 cb5865fb7b93a2ac4223fa6f862c8ce2b6190b9c

Whole-window captures, made-up data. Before is the integration tip without Pairing. The seven sheet views (approved earlier as Centered sheet) are in builds/docket-6wr/evidence/ with their befores, listed in evidence/manifest-all-views.json; the embedded pair is the top bar this pick changes. The top-bar pairs were retaken at the current tip. Against it, only the Pairing icon and its waiting badge differ. Against approved picture A, the icon and badge sit in the same place, and the selected-tab underline follows the current tip's style. Six sheet afters are byte-identical to the previous round. `after-compare-recording-658-light` changed only in its top bar: beta is no longer hidden behind "+1 more" by the double reservation.

Tests:
- New:
  - `pairing_button_opens_by_keyboard`;
  - `pairing_button_collapses_only_when_projects_overflow` (68 px words, 36 px icon once "+3 more" appears);
  - `pinned_project_opens_from_more`;
  - `hidden_tabs_open_from_more`.
- Expectations changed, each because the approved icon takes one tab's room at 1198. A new test covers each hidden project, checking it's listed under "+N more" and opens from there:
  - `project_marks_leave_room_for_overflow_and_shorten_long_names`: one pinned tab shown at 1198, not two.
  - `selected_in_place`: three tabs in place at 1198, not five.
  - `arrows_traverse_pinned_all_projects_tab`: Left from All projects still wraps to the last visible tab, which is now herald, not form-bench.
- The full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** top bar

At 1198 with many projects, one more project tab moves into "+N more" because of the Pairing icon, as approved.

One keyboard behaviour isn't pictured. Pairing comes first in the top bar's tab order, ahead of Local, though it sits to the right of +. It is the only order that keeps both existing tab-order contracts (Add machine next to the project tabs, Projects next to the footer).

Far screens don't show Pairing, and their layout is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
