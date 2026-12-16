---
id: docket-4kb.19
title: "Rail kit on Timeline triage and the copy-number control"
type: task
status: closed
priority: 3
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 247 merged into the integration branch at a5f7de3; combined gate on the identical tree f09b09b exited 0; installed and the window relaunched"
---

## For you

Timeline's triage actions (Still wanted, Park, close as stale, reasons, Undo) use the Rail kit, and the Copy number control on Board, Backlog and Work approvals becomes the kit's icon button without the reserved blank width.

## Why now

On 2026-12-15 you wrote: "see what we can do to replace a lot of these large buttons w/ icon buttons or prettier controls; let's do another 'prettify' pass on the whole site", and picked the Rail control kit (docket-q-5461dd04c82bdfda). Pull request 234 applied it to the List, step cards and the pull request card; the inventory in builds/docket-4kb.1/inventory.md lists what is left.

## Touches

Timeline triage rows; the copy-number control wherever it appears.

## Leaves alone

What triage records. Work approvals' layout is docket-4kb.10.

## How to check

Before and after captures at 658 and 1198 with long text: every control matches the kit sheet; each icon-only control has a tooltip and a name for the keyboard; actions that change records keep their words; nothing overflows.

## Risk or cost

Many small controls change shape at once; each screen's existing input tests must still pass.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
- 2026-12-15 user: From docket-4kb.10 (2026-12-15): the shared receipt row and Undo now cover Work approvals, the reader's Go feedback and Backlog. The Undo controls in timeline/triage.rs and graph/batch.rs were left on their old styles; this ticket adopts the shared receipt for both.
- 2026-12-15 user: Owner 2026-12-15, with a screenshot of a Timeline row on hover: "not a fan of the way the actions cover up the whole background for the timeline section". The hover actions (Still wanted, Move to Backlog, Close as stale) appear as an opaque dark box over the row's day strip, hiding the chart and half the ticket number. The mockups for this ticket must show the triage actions without covering the strip: for example a reserved action column, actions on a second line that opens under the row, or a compact kit icon group in the row's right edge beside the idle time.
