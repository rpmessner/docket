## Summary

Tickets: docket-8xg.1
Design: docket-8xg.1 docket-q-bef269be82d29432 3d67b265a05f54c7d5363fd311a6b8c436d7506bc23e79cd5393fa0e762c0a8c A: build as drawn
Visual change: docket-8xg.1/ticket-approved-1600: an approved ticket's reader offers Pause beside its approval
Visual change: docket-8xg.1/pause-question-1600: the Pause prompt lists what else waits and says the approval stays
Visual change: docket-8xg.1/epic-paused-1600: a paused epic's reader says what waits, who paused it and when it ends, with Resume
Visual change: docket-8xg.1/ticket-paused-1600: a paused ticket's reader shows the same pause line with Resume and Undo
Visual change: docket-8xg.1/paused-until-1600: a pause that ends when another ticket closes names that ticket
Visual change: docket-8xg.1/resumed-1600: after Resume the reader is back to the approved state

You can pause a ticket or an epic without removing your approval or stopping a build that has already begun. Pause and Resume are in the ticket reader. `docket pause ID [--until ID] --owner` and `docket resume ID --owner` write the same record.

```text
pause(ticket or epic, until?)
  approval stays; Go marks stay
  unused start grants go back, under the machine slot lock
  a launch that already redeemed its grant, or a build that began, carries on (rounds, merge)
  an epic pause covers tickets added later
resume, Undo, the until-ticket closing, or moving to Backlog -> pause ends
```

Coordinator holds stay separate. Running builds count once per terminal, even when a terminal owns several tickets.

Script contract v3: `ready --go --json` adds `pickup: "paused"` and an optional `pause: {ticket, by, at, until}`; `stalled --json` reports paused work as accounted, not stuck. The dispatch scripts that would need to learn `paused` (go-state.py, launch.py) are being deleted (instruction 0f5d44e14c5e on docket-euh), so they get no change here.

## Try it

Open an approved ticket in the window: the reader shows Pause beside its approval. Pause it, then see the pause line with Resume and Undo; on an epic, the line lists what else waits. Or run `docket pause <id> --owner`, check `docket ready --go --json` shows `pickup: "paused"`, then `docket resume <id> --owner`.

## Evidence

Captured: c2415b8775adfdc17d4bd2d6ef4b1b6fa9778169 9578e17b22cf682e4fc97119d7db35c7a82d4fe3

All pictures use a made-up ferry project in a private window at 1600 px, light theme. Compared with your pick A, five match pixel for pixel. `pause-question-1600` differs only in the approved wording: "Also waits: Publish the printable timetable. Your approval stays."

The capture driver clicked the real Pause epic, Cancel, Resume and Undo controls and checked the record after each.

- **Before:** no owner pause command, an unclaimed row under a paused epic, an unused grant held by paused work, no reader action, and an old grant still redeemable after Pause and Resume. Each was a failing test first.
- **After:** those tests pass: 127 slot tests, 33 stalled tests, the pause tests in the command line and core, and the contract and guard tests.
- The full gate, `verify-slots` and `verify-collisions` run in the publish, on the code merged with main.

## Merge Danger

**Door:** two-way

A new record and a new pickup value. Nothing is paused until you pause it.

**Blast Radius:** slots

A pause returns unused start grants. A wrong read could hold back a start or fail to. Scripts on contract v2 don't know `paused`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
