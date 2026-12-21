---
id: docket-f92
title: "Linked repo: only recorded pull requests can be approved"
type: feature
status: closed
priority: 2
parent: null
blocked_by: ["docket-v2x"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-18
close_reason: "Merged as pull request 351."
---

## For you
In a linked repo, only pull requests Docket recorded can be approved. Publishing records them; others are read-only. One that targets another recorded branch waits for its parent. Existing pull requests can be recorded deliberately. Copy: "Not from Docket. Managed on GitHub." and "Waiting for the one below it."

## Why now
Owner request (relayed by mac/t28, 2026-12-17), D3 of the linked code repo split.

## Touches
A record of published pull requests in the ticket folder; the Pull requests screen and the approval check for linked repos; a way to record an existing pull request.

## Leaves alone
Repos without a link.

## How to check
- An unrecorded pull request shows "Not from Docket. Managed on GitHub." and no Approve.
- A stacked pull request shows "Waiting for the one below it." until its parent merges.
- Recording an existing pull request makes it approvable.

## Risk or cost
Touches the merge approval path.

## Visual change
Yes

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
- 2026-12-17 user: 2026-12-17 on close: message mac/t2d (work_mac skills coordinator); it releases sk-rsl and sk-w5j (relayed by mac/t28).
- 2026-12-17 user: Design round running as a Claude Code Opus subagent of coordinator t2j6 in ../docket-recordedpulls (owner: Claude Code on Opus, docket-q-615fdfe40017b460); no Herdr terminal.
- 2026-12-17 user: 2026-12-17 owner (docket-q-235a457a4d8ec193, answering docket-q-1d4ce6fa28b08548): a pull request counts as from Docket when its head branch follows the build pattern '<kind>/<repo prefix>-<ticket id>-<slug>' and names an existing ticket in the linked repo's ticket folder; stacked pull requests are recognised the same way through the target branch. Publishing needs no extra step or command. 'Record in Docket' writes one committed line per pull request in the ticket folder, written only by the window as the owner. No docket hold side effect and no agent-callable record command.
