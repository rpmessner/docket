---
id: docket-euh.4
title: "One button and a menu in the Review desk"
type: feature
status: closed
priority: 2
parent: docket-euh
blocked_by: ["docket-euh.3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-27
closed: 2026-12-28
close_reason: "Merged in #668: one filled button per Review desk card, chat and ⋯ at the left"
---

## For you
Questions, pull requests, your steps and results each show one filled button. Chat becomes an icon, and Send answer appears once you type.

## Why now
A question card shows five buttons today, though you nearly always use one.

## Touches
- The bottom of question, pull request, step and result cards
- What the main button is once you have typed or commented

## Leaves alone
- Choosing between options on a question
- What each answer records
- Checks and pictures on pull requests

## How to check
Open a question: Accept is the only filled button. Start typing and it becomes Send answer. Ask for more evidence and Not now are behind "⋯".

## Risk or cost
Medium. Not now, Ask for more evidence and Cannot do take one more click. You see pictures before it is built. They cover results and a pull request with blockers.

## Visual change
Yes

## Details
The Review desk rows of the table, and decisions 14 and 16.

**Consumes:** the "⋯" menu and the list of actions.

- [ ] Each card matches its row in the table
- [ ] Clearing what you typed brings Accept back
- [ ] A pull request with blockers makes Send back the main button, and Approve is dimmed with the reason
- [ ] Results with comments make Send back with your comments the main button
- [ ] A chat that can't be opened says so in words, with a way to try again
- [ ] Every action on the list for these cards can still be reached (check 3)
- [ ] One filled button per pane (check 2)

Spec: `docs/specs/controls.md`. Design pack: `docs/specs/controls.design.md`. Both approved in docket-q-5d7ea5343b7721c1; this breakdown in docket-q-7997cd0246ae714d. Look picked in docket-q-9fa0be42c5d96b9d: buttons from B, dropdowns from A. One button and a menu picked in docket-q-5360b17cf11d0d0d. Mockup: `~/.cache/owner-chat/control-mockups/index.html` ("Every control" shows each kind and state).

## Notes
- 2026-12-27 docket: Backlog: Deferred by request
