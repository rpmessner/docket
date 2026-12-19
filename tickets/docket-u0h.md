---
id: docket-u0h
title: "Research results come back to the owner for review before any follow-up work"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-18
closed: 2026-12-19
close_reason: "Merged as pull request 411."
stage: "end"
---

## For you
When a research ticket's build finishes, its results come to you to read as a whole before anything is built from them. The ticket stops in a new **Results to review** state, not closed, and shows up in the window as its own item with the note readable in place (not only a path). Until you finish the review, docket refuses follow-up work drawn from it: new tickets citing it, gap questions, briefs and design rounds, guarded in the CLI the way Go is. Your review is one of: **Accept**; **Send back** with comments (free-text comments on note sections); or **Accept and next**: file tickets, discuss, or park. Only after Accept may the coordinator propose tickets, and each proposal cites the note sections it comes from.

Open for the spec: whether decision tickets get the same review; a research ticket that also has build children; how the guard recognises follow-up work (a derived-from link or children); where note comments live and how Send back reaches the build.

## Why now
Owner request from work_mac, 2026-12-18: "report this experience to the desktop docket coordinator and have it try to figure out a better process where research tickets can come back to me to review wholesale before any ticketing or tight-speccing or wayfinding is done on the results". In a work project, a research ticket's two notes (about 300 lines) merged as docs and reached the owner only as a multi-select question of 15 one-line gap labels. He answered it, 15 tickets were filed with Go and building started within hours, and he never saw the findings. A pick list of labels is not a review of findings.

## Touches
Ticket states (a review state for research results); the window (a review item with the note readable and commentable); the CLI guard on follow-up work; the dispatch skill (research close-out stops at review, proposals cite note sections). Skill changes go through the skills coordinator.

## Leaves alone
Existing work-project tickets and their queue; that coordinator keeps them as they are.

## How to check
A research build's report lands in Results to review. Docket refuses `new` with a derived-from link to it, a gap question and a brief until the owner accepts. The window shows the note and the three review choices.

## Risk or cost
Medium: a new ticket state touches the store, the window and the coordinator skills; it needs a spec and a picture round.

## Visual change
Yes

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
- 2026-12-18 user: Owner answers (docket-q-81df0a13bcca2fe2, 2026-12-18): 1) research tickets only for now; 2) review the parent before its children start (children of a research ticket wait for the owner's review); 3) a derived-from link the CLI checks. Owner: "after i get results we can start to spec & ticket".
