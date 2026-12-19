## Summary

Tickets: docket-2nt

Design: docket-2nt docket-q-860947a7fe5a9ed0 a184d608b1ed6b6604f05356e8d88ee54e2b625f662119254f7a72abd2765b27 Below the queue

Visual change: docket-2nt/queue658: narrow: an "Approved" section with its count sits below the tickets waiting for approval; shown collapsed.

Visual change: docket-2nt/queue1198: the same, wide.

Visual change: docket-2nt/approved658: narrow, section open (the default): each approved ticket with its state in colour (Ready, Building, Held, Waiting on you, design question) and Remove Go and Move to Backlog; both are locked with a reason while a build is running. Cropped to the section.

Visual change: docket-2nt/approved1198: the same, wide.

Visual change: docket-2nt/undo658: narrow: after Move to Backlog the count drops and a line says what happened, with Undo.

Visual change: docket-2nt/undo1198: the same, wide.

Visual change: docket-2nt/studio658: narrow: a second project opens its own section while the first stays collapsed; a blocked ticket names its blocker.

Visual change: docket-2nt/studio1198: the same, wide.

Work approvals now lists the tickets you have already approved, below the ones waiting for you, and lets you take the approval back. This builds your pick, "Below the queue". It is the control you looked for and could not find: an approved ticket had no Move to Backlog.

```diff
 Work approvals
   Awaiting approval        Approve / Move to Backlog
   Stalled                  unchanged
-  Approved                 a plain list, no actions
+  Approved  N  (open by default, collapses per project)
+    ticket · state pill in the Board colours · why it is held or what it waits on
+    Remove Go | Move to Backlog
+    while a build is running: both locked, "Both actions are locked during a build."
+    after either: one line saying what happened, with Undo
```

- **Remove Go** takes away your approval of that ticket. If an approved epic still covers it, it stays approved and the line names the epic; otherwise it goes to Backlog.
- **Move to Backlog** always parks it.
- A ticket approved only through its epic offers Move to Backlog, not Remove Go.

## A rule this changes

The spec said Undo never restores an approval that was taken away. This narrows that: the Undo on the line you get right after Remove Go or Move to Backlog in this section restores that exact approval and the ticket as it was, and only if nothing about the ticket or its approval changed in between. Undo anywhere else (Timeline, Backlog, closing an epic) still cannot restore an approval. I confirmed this reading with the build; say if you want the stricter rule back.

## Try it

After this is installed: Decisions, Work approvals, scroll below the waiting tickets to Approved. On a ticket that is not building, click Move to Backlog, read the line, click Undo.

## Evidence

Captured: e5417fd8dc2801c02d07eea6a92f67d3efe69fec fe8dc542c0676ac9bd64ac8315a6ee9d270ec903

Offscreen renders of the built window with made-up data (projects alpha and beta). "Before" is the same data on the code before this change; for the Undo rows it is the old screen after the same ticket was parked from the command line.

| Change | Before | After |
| --- | --- | --- |
| docket-2nt/queue658 | ![before](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/queue658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/queue658/built-after.png?raw=true) |
| docket-2nt/queue1198 | ![before](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/queue1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/queue1198/built-after.png?raw=true) |
| docket-2nt/approved658 | ![before](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/approved658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/approved658/built-after.png?raw=true) |
| docket-2nt/approved1198 | ![before](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/approved1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/approved1198/built-after.png?raw=true) |
| docket-2nt/undo658 | ![before](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/undo658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/undo658/built-after.png?raw=true) |
| docket-2nt/undo1198 | ![before](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/undo1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/undo1198/built-after.png?raw=true) |
| docket-2nt/studio658 | ![before](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/studio658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/studio658/built-after.png?raw=true) |
| docket-2nt/studio1198 | ![before](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/studio1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-2nt/studio1198/built-after.png?raw=true) |

- Tests click both actions and Undo in a headless window and check the saved approval; they cover epic-covered tickets, a building ticket refusing both actions, keyboard activation, two projects, and Undo being refused once the ticket or its approval has changed.
- A ticket can no longer show as both Building and Stalled: both now come from one reading of what is running; when that reading is unavailable the row says "Build state unknown" and locks both actions.
- `scripts/gate.sh` exited 0 at this head. That head merges pull request 198 (Backlog notice); both add a new kind of coordinator notice and both are kept.

**Not verified:** not tried in your real window, with a real coordinator being told, or on your own tickets. The pictures were rendered before the last two merges of the integration branch and not re-rendered. The three wide whole-window pictures are shown at half size so they fit the viewer. The lock reads what is running at the moment you click; it does not reserve the ticket against a build that starts a moment later. Undo can expire early when any other approval in the project changes.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Work approvals and the stalled list. The actions write the same approval and ticket files the existing buttons write; the new Undo is the one place an approval can come back without you approving again.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
