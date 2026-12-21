---
id: docket-xg4.37
title: "Status vocabulary: mockups for Mergeable, epic progress and Blocked"
type: task
status: closed
priority: 2
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 463."
stage: "end"
---

## For you
The rest of xg4.24's status vocabulary, pictured before it's built: the All projects pull request bar says Mergeable instead of Ready, and an epic shows its progress and count, plus Blocked when a child is blocked.

## Why now
xg4.24's approved spec names these, but its design rounds pictured only the Stalled mark (Pause bars) and the Children list (Row badges). Visible changes need pictures you pick, so the build left these out.

## Touches
The All projects pull request bar and epic rows in the window, using the shared styles from docket-xg4.23 and the marks picked for xg4.24.

## Leaves alone
The Stalled mark and Children list already built in xg4.24.

## How to check
A design round pictures each change (before and after, wide dark and compact light), then you pick.

## Risk or cost
Small; labels and marks only.

## Visual change
Yes

## Notes
- 2026-12-19 user: Also from xg4.24's build: footer parity (the stalled chip counts the operational Stuck ledger, not only claimed tickets with no running turn) and the Machines/far ticket views (separate remote summary) were not pictured; include both in this design round.
- 2026-12-19 user: Also: epic tickets' own presentation (reader epic metadata) still shows raw status; xg4.24 left it unchanged pending this design.
- 2026-12-19 user: Also: on the Board, a ticket waiting for a build slot shares the Blocked lane with owner-held tickets (pickup_rows pins it); pure dependency/claim vocabulary would put it in Ready. Picture where a capacity wait belongs.
