---
id: docket-1ph.8
title: "Rethink the right-hand decisions panel from the ground up"
type: feature
status: closed
priority: 1
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-21
close_reason: "PR #494 approved and merged at 87e8c8a9; installed (receipt generation 64) and the window relaunched on it"
stage: "end"
---

## For you
The decisions panel gets its tabs back as the way to move between kinds of work, keeps a combined view of everything that needs you, and loses the second bar of filters.

## Why now
Owner, 2026-12-20, after docket-d9w (pull request 451) put everything under one Needs you tab with a filter row beneath it: the primary tab bar no longer does anything useful; he likes tabs as the primary way to move between the tasks; and he also likes much of the combining and filtering. His original ask was only to combine Inbox and Work approvals; docket-1ph.7 records how that grew.

## Touches
The decisions panel tab bar and the Needs you screen from docket-d9w: its kind filter, its Open, Done, Saved and Dismissed filters, and the counts on the tabs.

## Leaves alone
Board, List, Graph, Timeline and Backlog; how answering, Go, Approve and steps work; the footer.

## How to check
A design round with the window real styles and a realistic amount of real work in it (not a handful of made-up items), at wide and narrow widths. Starting point to draw and vary: the primary tabs are the kinds (All, Pull requests, Questions, Your steps, Approvals, To read), All being the combined view, each with its count; the archive views (Done, Saved, Dismissed) are one small control on the same bar, so there is one bar, not two. Every option says where each old action lives. The owner picks; nothing is built before that. After the build every action from the six old tabs still works and the counts match.

## Risk or cost
Medium. It builds on docket-d9w code, which pull request 461 would remove from the work branch in the meantime if he approves it; this ticket must say which base it starts from once that is known.

## Visual change
Yes

## Notes
- 2026-12-20 user: Owner, 2026-12-20: initial design questions need their own mockups; words alone get misread. He answered docket-q-dd356fea552f1000 with the one-bar structure, but that answer was given from words. Instruction for the design round: draw rough mockups of the one-bar structure AND the two alternatives (two bars; kind tabs without All), with a realistic amount of real work, and ask him to confirm or change the structure from those pictures before any detailed layout work.
- 2026-12-20 user: Owner, 2026-12-20: "can we do more options than this??". Instruction for the first design round: exhaust the design space, at least six clearly different structures as rough mockups with a realistic amount of real work, not variations of one idea. Seed list, add more: (1) one bar of kind tabs with All first, archive as one control at the end; (2) the same kind tabs plus a second row for Open, Done, Saved, Dismissed; (3) kind tabs with no All tab; (4) his original ask only: the six old tabs with Inbox and Work approvals combined into one, five tabs; (5) a vertical rail of kinds with counts down the side of the panel and the list beside it; (6) tabs by state instead of kind (Needs you, Waiting on agents, Done) with kind chips as the filter; (7) one scrolling combined list where the tabs jump to each kind section rather than filter. He picks or mixes from pictures.
- 2026-12-20 user: Owner, 2026-12-20: "I am fine with how it is now for the time being, but I would like a ground up rethink of the whole interface on the right aside". Scope change, instruction for the coordinator: this ticket is now a ground-up rethink of the whole right-hand decisions panel, not only its tab bar and filters; retitle it to match. The current Needs you tab stays as the base (no interim undo). The first round still shows six or more clearly different whole-panel concepts as rough mockups with realistic amounts of real work; the seven tab structures listed above are inputs, not the limit. Start from what he does in that panel (read, decide, approve, do a step, look back at what is done) rather than from the existing tabs.
- 2026-12-20 user: Owner-chat, 2026-12-20: two findings from the owner using the current panel, for the rethink. (1) Finding an answered question now takes the Done filter plus the Questions kind filter; it used to be one click on the Answered tab. He asked whether it was still possible at all. (2) Change answer reopens the question at once with no way back except answering again, and the reopened card looks like a new question: no date, no earlier answer. He reopened docket-q-64c48439978f6059 (a Dec 13 triage-view question) this way and took it for a new, wrong redesign question. The concepts should show how answered questions are found and how a reopened one is marked.
- 2026-12-20 user: 2026-12-20 coordinator: the owner saw a set-aside question (docket-q-32b48e916a6ff78c) still listed under Open in Needs you. The rethink should decide where set-aside items live.
- 2026-12-20 user: 2026-12-20 coordinator: owner picked Review desk (docket-q-9509c50471fee74b) as the direction. Next: a second design round that draws Review desk properly (every kind of item open in the desk, the queue switcher, History, empty and narrow states, where every old action lives), then the owner approves those pictures before any build.
