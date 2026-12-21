---
id: docket-4kb.8
title: "Owner still cannot find how to move a ticket to Backlog: reproduce and fix"
type: bug
status: closed
priority: 1
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 227 merged: Move to Backlog is a visible button on every opened ticket; combined gate 0; installed at 5480181."
---

## For you

From wherever you are looking at a ticket, moving it to Backlog is visible and works.

## Why now

Third report. On 2026-12-15, after the Approval menu was added to the ticket reader (pull request 218) and the tabs under All projects (219), you wrote: "backlogging items is still not in the interface as something the owner can do". The headless tests say the path exists; you cannot find it, so either the installed window differs from the tests or the control is not where you look.

## Touches

Diagnosis first: reproduce against a copy of this repository's real tickets in an offscreen window, opening docket-fn8 from the Board, the List, the Graph, a step card and Work approvals, and record what each shows. Then the fix: wherever a ticket is shown with actions, Move to Backlog is a visible action, not only inside a menu.

## Leaves alone

Who may park work and what parking does.

## How to check

A picture of each place a ticket can be opened from, with docket-fn8, showing the Move to Backlog control; then you do it once in the real window.

## Risk or cost

The cause is unknown; do not guess. If the reader's menu is simply not noticeable, that is a design finding and goes back to you with pictures.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Created without an approved epic
