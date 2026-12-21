## Summary

Tickets: docket-7vd

Design: docket-7vd docket-q-c6493df60decd955 b18c9d368f8d08c6a1af5b8edba4cb104cd90e6b0d30163138fef7c84857e97a Choose a project

Visual change: docket-7vd/steps-658: narrow, All projects → Decisions: the Your steps tab exists with its count and lists the projects that have steps.

Visual change: docket-7vd/steps-1198: the same in the wide split.

Visual change: docket-7vd/approvals-658: narrow, All projects → Decisions: the Work approvals tab exists with its count and lists the projects with work to review.

Visual change: docket-7vd/approvals-1198: the same in the wide split.

With All projects selected, Decisions now has all five tabs. This builds your pick, "Choose a project". Before, Your steps, Work approvals and Answered vanished in that scope with no explanation, which is the likely reason you could not find Move to Backlog ("i still don't see any way to do this in the interface").

```diff
 All projects → Decisions
-  tabs: Questions, Pull requests (only)
+  tabs: Questions, Your steps, Pull requests, Work approvals, Answered
   Questions and Pull requests: every project's items in one list (unchanged)
+  Your steps, Work approvals, Answered: their count on the tab, and when opened:
+    "Choose a project to review work approvals."
+    one row per project that has items: mark, name, "2 ready · 9 approved"
+    click a row (or Tab to it and press Enter or Space): that project is selected with the same tab open
+    Back, or choosing All projects, returns to the list
+    nothing anywhere: the pane says so
+ a link or badge that opens a step or an approval while All projects is selected
+   goes to the project that owns it, or to this list when two projects share the ticket number
```

The count on Decisions under All projects is the sum of what the five tabs open.

## Try it

After this is installed: choose All projects in the project picker, then Decisions → Work approvals. You see one row per project with work to review. Click docket: you are on docket's Work approvals, with the Approved list and Move to Backlog as usual. Use the picker to go back to All projects and try Your steps.

## Evidence

Captured: 36b32670b27d0f91d8d89bbf427ad718741427bb 17ade3e69905f9fbc8edec292f70eaa2e0576fe2

Offscreen renders of the whole window with three made-up projects. "Before" shows the tabs that existed: Questions and Pull requests only.

| Change | Before | After |
| --- | --- | --- |
| docket-7vd/steps-658 | ![before](https://github.com/rpmessner/docket/blob/c6ea1dcf0920949b89e2f1a02503a256365d0bc0/docket-7vd/steps-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c6ea1dcf0920949b89e2f1a02503a256365d0bc0/docket-7vd/steps-658/built-after.png?raw=true) |
| docket-7vd/steps-1198 | ![before](https://github.com/rpmessner/docket/blob/c6ea1dcf0920949b89e2f1a02503a256365d0bc0/docket-7vd/steps-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c6ea1dcf0920949b89e2f1a02503a256365d0bc0/docket-7vd/steps-1198/built-after.png?raw=true) |
| docket-7vd/approvals-658 | ![before](https://github.com/rpmessner/docket/blob/c6ea1dcf0920949b89e2f1a02503a256365d0bc0/docket-7vd/approvals-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c6ea1dcf0920949b89e2f1a02503a256365d0bc0/docket-7vd/approvals-658/built-after.png?raw=true) |
| docket-7vd/approvals-1198 | ![before](https://github.com/rpmessner/docket/blob/c6ea1dcf0920949b89e2f1a02503a256365d0bc0/docket-7vd/approvals-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c6ea1dcf0920949b89e2f1a02503a256365d0bc0/docket-7vd/approvals-1198/built-after.png?raw=true) |

- Tests: the five tabs and their counts at both widths; rows only for projects with items; click, Tab, Enter and Space; Back and All projects; the wide split stays as it was; empty panes; a project with approved work but nothing pending has no badge; opening a step or approval from a badge or a link lands on the owning project; two projects with the same ticket number stay on the list.
- `scripts/gate.sh` exited 0.

**Different from the pictures you picked:** the made-up projects are alpha, beta and gamma, so marks and name widths differ; the rows, wording and counts are as pictured.

**Not verified:** not tried in your real window with your projects.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Decisions under All projects, and where links to steps and approvals land in that scope.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
