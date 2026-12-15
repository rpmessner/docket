---
id: docket-2nt
title: "Work approvals: take back a Go or move an approved ticket to Backlog at any time"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-fn8"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-14
closed: 2026-12-15
close_reason: "Work approvals lists approved, unfinished tickets below the queue with their state, Remove Go and Move to Backlog (locked while building) and Undo. Owner picked Below the queue. Gate 0."
---

## For you
On Work approvals you can take back a Go you gave earlier, or move an approved ticket to Backlog, at any time, not only in the seconds after approving it.

## Why now
On 2026-12-14 you wanted docket-fn8 parked. It carried your Go, and the window has no control for that: Move to Backlog on Work approvals is only offered on tickets you have not approved yet, Undo only right after approving, and Timeline only offers it on idle rows while hovering. I told you to use a button that is not there, and you answered "i can't see where i'm able to do this on that page". The only way today is an owner command in a terminal.

## Touches
- Work approvals: approved, not yet started tickets are listed with Remove Go and Move to Backlog
- Both go through the existing owner actions with receipts, and Undo works as for Go
- A ticket that is building is shown but its controls say why they are unavailable

## Leaves alone
- Who may approve or park: still only you, from the window
- Stale triage on Timeline
- Agents: no new command and no way for an agent to remove a Go

## How to check
Approve a disposable ticket, leave the page, come back: it is listed under approved work with both controls. Move to Backlog puts it in Backlog with the Go removed; Undo restores it.

## Risk or cost
The approved list can be long; it needs grouping or a collapsed section so it does not bury what is waiting for approval.

## Visual change
Yes

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
