---
id: docket-ju3
title: "Backlog: refused buttons say why, and buttons that cannot apply are not offered"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-14
closed: 2026-12-15
close_reason: "Backlog explains an incomplete proposal above locked buttons, asks the coordinator to complete it and reports delivery; Use epic approval only where an approved epic covers the ticket; the parking sweep skips epics with active children. Owner picked Notice. Gate 0."
---

## For you
On Backlog, a button that cannot do what you asked tells you so in plain words, in a line you cannot miss, and says what happens next. Buttons that cannot apply to a row are not offered.

## Why now
On 2026-12-14 you clicked "Use epic approval" and "Approve" on dot-7zo and said "the buttons don't seem to do anything". They were refused: the ticket was written before approvals required the seven proposal sections, so docket would not approve it. The refusal appeared as an unstyled line above the row ("dot-7zo · dot-7zo: Missing: ## For you, ## Why now, …") with only Dismiss, which reads like another row, uses markdown heading names, and gives you nothing to do. Also dot-7zo is itself an epic, so "Use epic approval" could never apply to it, and it was parked by the automatic sweep while one of its children was still open.

## Touches
- Backlog rows: a refused button shows a coloured refusal on that row, worded for you ("This ticket was written before proposals were required. Its coordinator has to complete it before you can approve it."), not a list of headings
- A row whose proposal is incomplete says so before you click, and Approve and Use epic approval are shown unavailable with that reason, as Work approvals does
- "Use epic approval" is not offered on an epic or on a ticket with no approved epic
- The coordinator is told (the same notice route as other owner actions) that you tried to approve an incomplete ticket, so the fix does not depend on you reporting it
- The automatic sweep does not park an epic that still has open or in-progress children

## Leaves alone
- The rule that a ticket needs a complete proposal before it can be approved
- Who may approve or park
- Timeline triage and Work approvals layout

## How to check
With a parked ticket that lacks the sections: Backlog shows it as incomplete with both approve buttons unavailable and the reason. With a complete parked ticket: Approve moves it to approved work with Undo. An epic row has no "Use epic approval".

## Risk or cost
The sweep change alters which epics get parked automatically; an epic left open with stale children stays on the board until someone closes it.

## Visual change
Yes

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
