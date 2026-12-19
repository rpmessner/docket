---
id: docket-5fb
title: "Rerun the far-coordinator trial on work_mac (after sk-g3x)"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Owner ran the far-coordinator retrial from the desktop (step docket-s-e5db0b73e3810ead) and marked it done with no error; reported pass to work_mac's skills coordinator."
---

## For you
Start for a far coordinator on work_mac works again from the desktop window now that work_mac's skills links point at the main skills checkout (sk-g3x).

## Why now
work_mac's skills coordinator (mac/t2d, relayed by mac/t28, 2026-12-17) asked for a rerun of the far-coordinator trial (docket-4bo.13) and a pass or fail with the error.

## Touches
Nothing in code; an owner trial from the desktop window.

## Leaves alone
The skills project on work_mac: mac/t2d is its live coordinator, so the trial must not start a second one.

## How to check
On the desktop window, select work_mac, pick a project with no live coordinator, click Start: the line shows an address with Focus; Focus opens its terminal here.

## Risk or cost
Starts one coordinator on work_mac, by the owner.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
