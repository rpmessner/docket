## Summary

Tickets: docket-4kb.17

Design: docket-4kb.17 docket-q-4ae8329c8ecbc14d 314219f8d6cd07a49094ff8c07f4bcf94a174e1d50a683fa79fd560282e9f631 Grouped

Visual change: docket-4kb.17/steps-658: narrow window, Your steps: a step's two pictures side by side with captions; a long command wrapped inside its box with a Copy button; Retry with an icon.

Visual change: docket-4kb.17/steps-1198: the same in the wide split.

Visual change: docket-4kb.17/pull-detail-658: narrow window, an opened pull request: failed and running checks as rows with View run; the evidence summary with a status strip; screenshots as a Before / After grid with captions above.

Visual change: docket-4kb.17/pull-detail-1198: the same in the wide split.

Visual change: docket-4kb.17/pull-list-658: narrow window, the pull request list while refreshing and checking evidence.

The remaining controls on step cards and in an opened pull request are your pick, "Grouped".

```diff
 step card
-  pictures stacked as text links; a long command ran under the Copy button and off the edge
+  the two pictures side by side as a pair, caption and enlarge under each
+  the command wraps on whole arguments inside its box; Copy keeps its place at the right
+  Copy and Retry are kit buttons with an icon and their word
 opened pull request
+  failed and running checks: one row each, the outcome in words, "View run" at the right
+  evidence: one status strip (Tickets, Design, Captured), then the changes table
+  screenshots: a Before / After grid, caption above each picture
 pull request list
+  Refresh shows progress in place
```

Nothing is added or removed; every control does what it did. The Approve / Send back row from pull request 237 is untouched.

Two things beyond the look:
- **The long-command overflow is fixed** (it was a real fault, visible in the Before pictures).
- **Selecting a wrapped command by dragging copies it as one line**, the same text as Copy. Without this, a wrapped command pasted from a selection would have carried line breaks and could run as half a command.

## Try it

After this is installed: Decisions → Your steps, open a step with a long command. It wraps; press Copy and paste it somewhere: one line. Then Decisions → Pull requests, open one with failing checks and screenshots.

## Evidence

Captured: a5f7de3d12923a8e0ec0ad565f48a89f28c9bf8f 39417f827deeb5b3f94dd3d3c32a86f9cfd86a06

Offscreen renders of the whole window with made-up steps and one made-up pull request.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.17/steps-658 | ![before](https://github.com/rpmessner/docket/blob/c733e52bb07b7db1ab6bc908aad5836c14683ca1/docket-4kb.17/steps-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c733e52bb07b7db1ab6bc908aad5836c14683ca1/docket-4kb.17/steps-658/built-after.png?raw=true) |
| docket-4kb.17/steps-1198 | ![before](https://github.com/rpmessner/docket/blob/c733e52bb07b7db1ab6bc908aad5836c14683ca1/docket-4kb.17/steps-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c733e52bb07b7db1ab6bc908aad5836c14683ca1/docket-4kb.17/steps-1198/built-after.png?raw=true) |
| docket-4kb.17/pull-detail-658 | ![before](https://github.com/rpmessner/docket/blob/c733e52bb07b7db1ab6bc908aad5836c14683ca1/docket-4kb.17/pull-detail-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c733e52bb07b7db1ab6bc908aad5836c14683ca1/docket-4kb.17/pull-detail-658/built-after.png?raw=true) |
| docket-4kb.17/pull-detail-1198 | ![before](https://github.com/rpmessner/docket/blob/c733e52bb07b7db1ab6bc908aad5836c14683ca1/docket-4kb.17/pull-detail-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c733e52bb07b7db1ab6bc908aad5836c14683ca1/docket-4kb.17/pull-detail-1198/built-after.png?raw=true) |
| docket-4kb.17/pull-list-658 | ![before](https://github.com/rpmessner/docket/blob/c733e52bb07b7db1ab6bc908aad5836c14683ca1/docket-4kb.17/pull-list-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c733e52bb07b7db1ab6bc908aad5836c14683ca1/docket-4kb.17/pull-list-658/built-after.png?raw=true) |

- Tests: Copy puts the exact command on the clipboard; a drag-selection of the whole wrapped 160-character command equals it; other selectable text keeps its line breaks; Retry reloads the failed picture; View run opens the same link; enlarge opens the viewer on that picture; Tab order follows what is shown; the command never passes under Copy or the panel edge at 658, 1198 and the narrowest pane; the Approve / Send back row has the same bounds as before.
- `scripts/gate.sh` exited 0 (556 window tests).

**Different from the picture you picked:**
- The evidence strip is one continuous dark strip with green ticks and words, where the picture had three tinted boxes. I had flagged that those boxes looked like buttons; they are status, so the build drew them as status. Say if you want the boxes back.
- A written result keeps its real multi-line height, so the buttons under it sit a little lower.
- The top bar and the hide-Decisions icon merged since the mockup appear in every picture; the pull list shows the new action-first order.

**Not verified:** not tried in your real window or against a real pull request.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Step cards and pull request details, where you do your own steps and review work. One change outside them: how a text selection across a wrapped command is joined, limited to step commands and covered by a test for both cases.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
