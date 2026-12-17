---
id: docket-qe3
title: "Start a missing chat session on another machine"
type: task
status: in_progress
priority: 2
parent: null
blocked_by: []
related: ["docket-tc8"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: null
close_reason: null
---

## For you
When you press Focus on another machine's project and its chat session is gone, docket starts that chat there instead of only warning and showing the coordinator.

## Why now
docket-tc8 made remote Focus navigation only: starting a session on another machine is a write and needs its own reviewed remote action.

## Touches
A reviewed remote action that asks the far docket to run the paired launcher with --expect the far coordinator, starting only the missing chat; the far record and receipt; the warning path in remote Focus becomes the start path.

## Leaves alone
Local Focus, notices, and remote Start (already paired).

## How to check
Fake far machine: Focus with the chat gone sends the reviewed start once, never twice for one click, shows the new chat here; a refused or uncertain start keeps the coordinator shown with a warning. Then a trial with work_mac.

## Risk or cost
A remote write that starts an agent session; must never duplicate the coordinator or start a chat for a different coordinator.

## Visual change
No

## Details
Follow-up named in builds/docket-tc8/report.md.

## Notes
- 2026-12-16 docket: Backlog: Created without an approved epic
