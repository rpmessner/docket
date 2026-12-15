## Summary

Tickets: docket-4kb.23

Fixes the Graph's epic menu closing right after it opens. You said: "clicking on the dropdown in the graph view, the dropdown immediately disappears after it opens, nothing keeps it open".

**Cause.** Every time the window re-read the project (which it does continually, even when nothing changed), the Graph rebuilt its diagrams and closed the menu as part of the rebuild. My first guess, keyboard focus being taken away, was wrong: the build reproduced the fault and moving dots alone did not trigger it; a refresh did.

```diff
 Graph, when the project is re-read
-  rebuild the diagrams and close the jump menu
+  rebuild the diagrams and keep the menu open, with the highlight on the same epic even if the list reorders
+  close it only if the highlighted epic is no longer in the list
 still closes on
   choosing an epic, Escape, a click outside, leaving the Graph, switching project
```

Nothing about how the menu looks changes.

## Try it

After this is installed: Tickets → Graph, inside an epic, click "2 of 6". The list stays open. Choose another epic; open it again and press Escape; open it and click elsewhere.

## Evidence


Captured: a5f7de3d12923a8e0ec0ad565f48a89f28c9bf8f 31255d87a88a62b390da53ce30e5ca958241b685

No pictures: nothing visible changes except that the menu stays.

- **Before**, a new test on the unfixed code: press and release on the counter in the wide split with a building ticket, then 24 frames with one re-read of the same project at frame 12:

```text
test input_tests::board_lanes::breadcrumb::jump_to_epic ... FAILED
menu gone at frame 12
```

- **After:** the same test passes, with 14 more: choosing an entry, Enter, arrows, Space, Escape, a press outside, switching to List and back, switching project and back, and an epic disappearing from the list while the menu is open.
- Checked for the same fault with the same kind of test, real pointer input then 12 timed redraws: the right-click menus (Board ticket, List ticket, project, tab, question evidence, pull request, selected text, step command), the Approval menu in the ticket reader, and the project pickers. All stayed open; none needed a change.
- `scripts/gate.sh` exited 0 (556 window tests).

**Not verified:** not tried in your real window, where the exact timing of the re-read is not known to the test. The footer's build limit menu is in pull request 245 and was not part of this check.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

One menu's open state in the Graph.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
