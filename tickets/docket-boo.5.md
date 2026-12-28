---
id: docket-boo.5
title: "Home's lanes: stuck, building, finishing, on deck, blocked"
type: feature
status: in_progress
priority: 2
parent: docket-boo
blocked_by: ["docket-boo.2","docket-boo.3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: null
close_reason: null
---

## For you
The top of Home, for one project or all of them. You can open it and try it while the Board is still the first tab.

## Why now
This is the part that answers what's building, what's on deck and what's blocked.

## Touches
- A new page in the window, opened by a command for now

## Leaves alone
- The Board and the other tabs
- The Decisions tabs: Home only links to them

## How to check
Open Home for all projects on a busy day. Without scrolling in a normal window, you can see what is stuck, building, finishing, on deck and blocked.

## Risk or cost
A large new page. You pick from pictures before it is built, starting from layout B.

## Visual change
Yes

## Details
Decisions 10 to 20, 30 and 31, and the matching rows under "What the page says".

**Consumes:** the command's page data and the list of causes.

- [ ] Large, normal and narrow windows as in the mockup; at least five tickets per lane, more in a taller window, and "Show N more"
- [ ] States with the spec's words: first read, nothing building, nothing finishing, nothing on deck with its reason and link, nothing blocked, no tickets, Herdr not answering, GitHub not answering, one project unreadable
- [ ] Until the start order is read, On deck says so and gives no places
- [ ] A row under Waiting for you opens that question, step or pull request
- [ ] A build's terminal opens from its card, and only when it is live
- [ ] A ticket number shows whole or not at all; Copy number works
- [ ] No time in stage, round or test state is guessed (decision 36)
- [ ] Everything works by keyboard
- [ ] Pictures compared with the mockup, dark and light

Spec: docket `docs/specs/home.md`. Design pack: docket `docs/specs/home.design.md`. Both approved in docket-q-db6e47c0565b684f; this breakdown in docket-q-0ef0f70a6ef8a409. Mockup: layout B, picked in docket-q-60d972c9905a2085.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
