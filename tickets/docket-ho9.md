---
id: docket-ho9
title: "Find a ticket by its number and act on it where you read it"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-2nt"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 218 merged: reader Approval menu with lock and Undo, step and question links open the reader, numbers on hover with copy, pinned Approved line. Gate 0."
---

## For you
When something names a ticket and asks you to act on it, you can get from the name to the action in one step: the ticket number is shown wherever a ticket is listed, and Move to Backlog (and the other approval actions) are offered where you read the ticket, not only at the bottom of one list.

## Why now
On 2026-12-15 a Your steps card asked you to move docket-fn8 to Backlog and you could not find how: "i'm having an extremly hard time finding a ui surface that lets me do this, we have like all these different task views and not all of them show you what the ticket number is, and i see no button that says 'move to backlog' on any of them". The control exists only under the Approved disclosure at the bottom of Work approvals, below every waiting card, and the step card's link opens the ticket without offering it.

## Touches
- The ticket reader: the approval actions that apply to that ticket (Approve, Remove Go, Move to Backlog), with the same locks and wording as on Work approvals
- Step cards and question cards that name a ticket: the link lands where the action is
- An inventory of every ticket listing (Board cards, List, Graph, Timeline, Backlog, Work approvals, Approved, step and question cards) and whether it shows the ticket number, with the ones that do not shown in the mockups
- Where the Approved list sits on Work approvals, if the mockups show it is better near the top or behind its own tab

## Leaves alone
- Who may approve or park (owner only) and what the actions do
- The Undo receipts
- Layout of the views beyond adding the number

## How to check
From a step card naming a ticket: one click on the ticket link, and Move to Backlog is visible without scrolling at 658 and 1198. Every listing in the inventory shows the ticket number.

## Risk or cost
Board cards are small; adding the number costs a line or crowds the title. The mockups must show real-length titles.

## Visual change
Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
