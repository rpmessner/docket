---
id: docket-mrx
title: "The coordinator button in the footer changes what it starts depending on the selected ticket"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-21
closed: 2026-12-23
close_reason: "merged #544 as 7e38348bd586cdf228821aea4585bb7a35a193ea"
stage: "end"
---

## For you
The Start and Focus button at the bottom of the window always tells you what it will start, and you can always reach the repo coordinator and its chat, whichever ticket is selected.

## Why now
Owner, 2026-12-21: "the focus/start button sometimes launches chat, sometimes doesn't, it sometimes launches the coordinator in a tab named coordinator and sometimes launches it as coordinator ticket-nnn" and "I can't tell the difference, they're both in the same place". That day the button started a coordinator for one initiative while the repo had no coordinator at all, leaving 37 approved tickets with nobody working them.

## Touches
The footer status slot in the window (view.rs, connection.rs, connection/initiative.rs). Today the slot shows the repo coordinator controls, but when the selected ticket (or the highlighted epic on the board or graph) belongs to an initiative, the initiative line replaces them in the same spot. The button then reads Start or Focus as before but starts or focuses a coordinator for that one initiative: a tab named "coordinator <epic>", no chat. With no initiative selected the same spot starts the repo coordinator and its chat, in tabs named "coordinator" and "chat". While an initiative ticket is selected the repo button cannot be reached.

## Leaves alone
What coordinator-start does for --pair and --scope; initiative coordinators themselves; the global coordinator control.

## How to check
A design round first: pictures of the footer with a repo coordinator live and absent, an initiative coordinator live and absent, and both combined, at wide and narrow widths; the owner picks. After the build: with a ticket of an initiative selected, the owner can tell from the footer alone which coordinator each button starts, can start or focus the repo coordinator and chat without changing the selection, and the tab that opens matches what the button said.

## Risk or cost
Small to medium. The footer is tight at narrow widths, so two controls may not fit side by side.

## Visual change
Yes

## Notes
- 2026-12-21 docket: Backlog: Created without an approved epic
- 2026-12-21 user: Owner to coordinator, 2026-12-21: "so that focus button is kinda buggy, it doesn't always start right away and also having the same button do two different things depending on what you have selected isn't great ux". For the design round: (1) one control never means two things by selection; (2) the build must also find why Start or Focus sometimes does not act at once, and show that something is starting.
