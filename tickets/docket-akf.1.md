---
id: docket-akf.1
title: "Wording and layout pass on the Go tab, Board and steps: the leftovers from the four basic questions"
type: task
status: closed
priority: 2
parent: docket-akf
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Window uses the adopted vocabulary (Work approvals, Approve, Approved via, Withdraw approval); buttons under row text; ended turns stay in Building marked as such; resume boilerplate removed; empty lanes and contradictory Done counts dropped; README and spec updated; gate exits 0. CLI and agent wording unchanged by decision."
---

## Why
The four tickets of this epic each left small things "for the wording pass". Collected here so the epic is not closed with them lost. Each was seen in a capture reviewed by the coordinator on 2026-12-14.

## What to fix
- Go tab: "New, needs your decision" rows put their buttons under the text and the older rows beside it; "Mark all go" sits above the New section although it does not apply to it (docket-s2p).
- Board: a card whose build turn has ended sits in the Ready lane with a green edge beside the words "turn ended" (docket-cl2).
- Steps: "Agent's next step: Resume <ticket>" is boilerplate the owner does not need; show the follow-up only when it says something (docket-fow).
- Epic tiles: "Finished · N closed" is drawn in the link colour although only the tile is clickable; a tile can read "1/1 done" above "Done 0"; closed tickets with no epic appear as a "No project" tile under Finished (docket-b1a).
- The outside design review asked for one vocabulary: the tab is called Go, its actions say Approve, Mark go, Backlog, Keep in Backlog, Remove go. Propose one set of words to the owner (a question with the table of current and proposed labels) before changing them; the rest of this list needs no decision.
- Remote: the Confirmed line shows a raw timestamp; fixed in docket-4bo.11, check it here.

## Acceptance
- [ ] Each item fixed or answered with a reason, with before and after captures at 658 and 1198
- [ ] The vocabulary table put to the owner and his answer applied
- [ ] README updated for what a reader now needs to know about the four basic questions (the house rule at an epic close)

## Notes
- 2026-12-14 user: Also from the outside design critique (points 2, 3, 4), to include in the vocabulary table put to the owner: "Ready" means unblocked on the Board but unblocked-and-unapproved in Go; "project" means a repo in the picker but an epic in "No project"; the Graph printed "2 undecided" although docket-dnc.45 removed that state; README says "The ticket pane still shows the last project you chose" although docket-dnc.37.26 changed it. Check each against the current window.
