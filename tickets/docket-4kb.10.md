---
id: docket-4kb.10
title: "Work approvals: redesign the whole screen, including the Stalled section"
type: feature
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
close_reason: "Pull request 236 merged: Work approvals as a ledger grouped by who acts next, one receipt strip, quiet design rows; publish gate 0 on the merged tree; installed at 2fd6f30."
---

## For you

A redesigned Work approvals screen: what is new, what is approved and waiting, what is stalled and why, and what you can do about each, without text running out of its box.

## Why now

On 2026-12-15 you sent a screenshot of Work approvals in the narrow Decisions pane: the "Needs design approval" boxes cut their text at the edge ("No options yet. The coordinator needs to send mockups" runs out of the box), and wrote: "have overflow in this screen too, that whole stalled section could use a redesign … the whole work approvals section".

## Touches

Decisions → Work approvals at every pane width: the receipt line with Undo, New needs your decision, Awaiting approval, the Approved list and its Show control, Stalled rows with their reason boxes, Finished epics, the build limit control. First a test that measures every text run against its box at the narrowest pane width.

## Leaves alone

Who may approve, park or undo, and what each action does. The other Decisions tabs.

## How to check

With thirty approved tickets, seven stalled with long titles and reasons, and three new: at the narrowest pane, 658 and 1198 nothing is cut at an edge or overlaps; each stalled row says in one glance why and who acts next; your actions are visible without opening a menu.

## Risk or cost

Overlaps the Backlog tab fix and the control kit: this round uses the kit once picked, and the Backlog fix lands first.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
- 2026-12-15 user: Owner 2026-12-15, with a screenshot of the Approved 4 bar and its Show control: "the show button is a jump link, but it looks like a dropdown, i don't like this design". The redesign must not style a jump link as a dropdown; the duplicate Approved bar and Approved section header also read as two of the same thing. Also: the red 'Needs design approval / No options yet. The coordinator needs to send mockups.' box reads as an alarm for the owner when it is a coordinator to-do; separate waiting-on-you, coordinator-has-it and nobody-has-it by colour and wording.
