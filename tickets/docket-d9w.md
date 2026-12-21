---
id: docket-d9w
title: "Merge Inbox and Work approvals into one tab"
type: feature
status: closed
priority: 2
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-18
closed: 2026-12-20
close_reason: "Merged as pull request 451."
stage: "end"
---

## For you
One tab, provisionally "Dashboard", replaces the separate Inbox and Work approvals tabs: everything that needs you (questions, Your steps, pull requests waiting for Approve) in one place. Before anything is built, you see several radically different layouts side by side, rendered from the window's real styles, and pick one.

## Why now
Owner, 2026-12-19: "I think the 'inbox' tab and 'work approvals' tab might be good to be merged into one 'dashboard' tab or something appropriately named, we can do an 'exhaust the design space' pass".

## Touches
The top-level tabs and their navigation, the Inbox (with its Saved and Dismissed filters) and Work approvals screens, the needs-you counts on the tab bar, and the window tests that open those tabs.

## Leaves alone
Board, Graph, List and Timeline; how questions, steps and approvals work (answer, Go, Approve); the footer.

## How to check
A design round lands in docket: 4 or more distinct layouts from the prototype skill's UI branch (exhaust the design space: the pstack principle was folded into prototype when imported), each critiqued with ux-critique, with the name of the tab as part of each option. The owner picks one. After the build: one tab, the counts match the old two tabs' total, and every action from both old tabs still works from the new one.

## Risk or cost
Navigation change: the owner runs the information-architecture skill before the mockups, per design-pack. Many window tests name "Work approvals" and need moving.

## Visual change
Yes

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
- 2026-12-18 user: 2026-12-19 IA (owner-chat): audit of the decisions strip: Inbox (messages; Saved/Dismissed folders), Questions, Your steps, Pull requests, Work approvals (awaiting Go, approved, held), Answered. Owner picked B (docket-q-87b607c851f2ba9b): one tab for everything that needs you, filterable by kind, with archives as filters inside it; the strip collapses to that tab. Round 2 (name, order, messages, archive, count, projects) is docket-q-1d6b2a33924dd296.
- 2026-12-18 user: 2026-12-19 IA outline done: notes/2026-12-18-decision-needs-you-tab-ia.md (round 2 docket-q-1d6b2a33924dd296: yes to all six). The design round explores layout and name within that structure.
- 2026-12-18 user: Information-architecture outline (owner, with docket-chat, 2026-12-19): notes/2026-12-18-decision-needs-you-tab-ia.md. One tab for everything that needs you, with Open, Done, Saved and Dismissed filters, grouped by kind, a quieter To read section, and a count of decisions only. Design round: 4 or more variants within that structure, each offering a tab name.
- 2026-12-18 user: The outline note notes/2026-12-18-decision-needs-you-tab-ia.md is not carried by the records tool (notes/ isn't a records folder). d9w's real build must commit it with its change.
