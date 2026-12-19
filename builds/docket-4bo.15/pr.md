## Summary

Tickets: docket-4bo.15

Design: docket-4bo.15 docket-q-f65c49d697ae97a3 a3b184cfe0d50d3e68c87a50ea45363615891cf07b679670fa544cc1b51157ee In the machine strip

Visual change: docket-4bo.15/reader-658: the narrow ticket reader replaces the results, with source, Read only and age in the machine strip.

Visual change: docket-4bo.15/reader-1198: List and reader sit side by side with a document link and no ticket actions.

Visual change: docket-4bo.15/board-1198: Board groups eight tickets by project and work state under Tickets.

Visual change: docket-4bo.15/stale-1198: a failed section keeps the last good rows, changes the age colour and offers Retry.

With another machine selected you can now read its tickets. This builds your pick, "In the machine strip": the strip under the machine names says which machine and project you are reading, that it is read only, and how old the reading is.

```diff
 another machine selected
   Decisions                      questions, steps, pull requests (as before)
+  Tickets                        Board, List, Graph, Timeline, Backlog, read only
+    ticket reader                title, state, body and its documents; no ticket actions
+    project chips, All projects  switch within that machine
+    pins, search, Back/Forward   kept per machine; switching to Local and back restores them
+  machine strip                  "work_mac · alpha", Read only, "Tickets read 1 min ago", Refresh
+    a read fails                 last good rows stay, the age changes colour, Retry replaces Refresh
```

## Try it

After this is installed here and docket on work_mac is updated to match: select work_mac in the machine strip, open Tickets, choose All projects, open List, search, open a ticket and one of its documents. Switch to Local and back: the same search, project and ticket are still there. Alt+Left and Alt+Right move through that machine's own history. There are no Approve, park or edit controls anywhere under Tickets.

## Evidence

Captured: 9babb24f73a3c7a011eb3f41b845677c18737107 ef95f911f0326f71e5e2bcda2e67944009c4ac58

Offscreen renders of the built screens with made-up data (projects alpha and beta); "before" is the far screen without Tickets. The build compared its renders with these files before the last two merges of the integration branch and found no changed pixels; they were not re-rendered after those merges.

| Change | Before | After |
| --- | --- | --- |
| docket-4bo.15/reader-658 | ![before](https://github.com/rpmessner/docket/blob/ad824c7da294c3506c3f056e1d9d8f5782bf6906/docket-4bo.15/reader-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ad824c7da294c3506c3f056e1d9d8f5782bf6906/docket-4bo.15/reader-658/built-after.png?raw=true) |
| docket-4bo.15/reader-1198 | ![before](https://github.com/rpmessner/docket/blob/ad824c7da294c3506c3f056e1d9d8f5782bf6906/docket-4bo.15/reader-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ad824c7da294c3506c3f056e1d9d8f5782bf6906/docket-4bo.15/reader-1198/built-after.png?raw=true) |
| docket-4bo.15/board-1198 | ![before](https://github.com/rpmessner/docket/blob/ad824c7da294c3506c3f056e1d9d8f5782bf6906/docket-4bo.15/board-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ad824c7da294c3506c3f056e1d9d8f5782bf6906/docket-4bo.15/board-1198/built-after.png?raw=true) |
| docket-4bo.15/stale-1198 | ![before](https://github.com/rpmessner/docket/blob/ad824c7da294c3506c3f056e1d9d8f5782bf6906/docket-4bo.15/stale-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ad824c7da294c3506c3f056e1d9d8f5782bf6906/docket-4bo.15/stale-1198/built-after.png?raw=true) |

- Rendered tests at 658 and 1198 visit all five ticket views, both projects, All projects, search, history, machine switching and document reading.
- An older or failed read never shows as an empty list; a late reply for a ticket you have left is dropped.
- `scripts/gate.sh` exited 0 at this head.

**Not verified:** nothing was read from a real second machine; no timing over a real connection; not run on macOS. Documents are text only, up to 1 MiB, and links inside them do not open. One protected file changed with my authorization: an existing optional feature moved between two entries in `crates/docket-platform/Cargo.toml`, no new packages.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Adds read-only screens for the far machine. Local views share some list and timeline code with them.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
