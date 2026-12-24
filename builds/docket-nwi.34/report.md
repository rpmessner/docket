# docket-nwi.34 design round: lapsed grants

Written by the coordinator (t5cg), not the build. The coordinator stopped the build terminal (t62t) after it had sent its pictures and before it wrote this report. Everything below comes from the build's `[docket-nwi.34 images]` message and the pictures themselves.

## Options

- **A, Ticket only:** a ticket whose grants ran out unused moves to the Stalled lane with "Grant ran out unused · N times". The footer's existing Stalled button counts it, and the Stalled List names the ticket and reason.
- **B, Ticket and project (the build's recommendation):** A, plus a warning under the capacity line, "Harbor · 3 grants ran out unused", with the launcher's refusal reason when there is one, and a Stalled mark on the project tab.

In both options a project whose grant starts in time (Kiln) is unchanged.

## Pictures

Native captures in a private headless window with made-up data, at 1198 dark and 658 light, in `~/dev/utils/docket-nwi.34-lapsed/.pi/design/docket-nwi.34/<width>/`: `before`, `a-ticket-board`, `a-footer`, `a-stalled-list`, `b-capacity`, `b-project-row` and `healthy`. They were published to pr-assets at 662546e6 and filed as docket-q-fe5dd675cfe2c5a1.

## Open points for the build after the pick

- Showing the launcher's reason needs `docket slot launch-failed` to accept a reason.
- Keep the `docket stalled --json` side compatible with docket-nwi.41 (the job kind of each slot wait).

Image: https://github.com/rpmessner/docket/blob/662546e67c149534beccd7ad679364535f8143cd/docket-nwi.34/board-1198-dark/ticket.png?raw=true
