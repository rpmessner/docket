---
id: docket-boo.4
title: "The same words in List, Graph and the open ticket"
type: feature
status: closed
priority: 2
parent: docket-boo
blocked_by: ["docket-boo.2","docket-boo.3"]
related: ["docket-aig"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-28
close_reason: "Merged in #664: one ticket-state reading for List, Graph, reader, Board and footer; aligned status column"
---

## For you
Building, Finishing up, On deck, Blocked, Stuck, Done and "Needs your approval" mean the same thing wherever you see a ticket. The footer says how many are stuck.

## Why now
Today one view can say "ready" while another says "third in line". This also settles the parked question of what "stalled" means (docket-aig).

## Touches
- List, Graph, open tickets and the footer: words, marks and the List's filter
- Which of the Board's lanes a ticket sits in

## Leaves alone
- The layout of those views
- Timeline, which Triage replaces (docket-q-5d97aacdb7750363)
- The Board's lanes, which stay until Home replaces them

## How to check
Pick a few tickets and look at each in List, Graph and opened. The word and reason are the same every time.

## Risk or cost
Medium. Many screens change at once. You pick from pictures before it is built, starting from layout B.

## Visual change
Yes

## Details
Decisions 1, 2 and 37, and the count in decision 34. The footer keeps opening what it opens today until Home replaces the Board.

**Consumes:** the ticket state, its reason and its cause.

- [ ] No view except Timeline keeps a rule of its own for a ticket's state
- [ ] For every open ticket in every tracked project, all views except Timeline agree with the command (check 1)
- [ ] Pictures of every state and its mark in each view, dark and light
- [ ] An unreadable hold or question shows as Blocked and says so
- [ ] docs/specs/status-vocabulary.md says the Home spec replaces it, and docket-aig is reported ready to close

Spec: docket `docs/specs/home.md`. Design pack: docket `docs/specs/home.design.md`. Both approved in docket-q-db6e47c0565b684f; this breakdown in docket-q-0ef0f70a6ef8a409. Mockup: layout B, picked in docket-q-60d972c9905a2085.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
