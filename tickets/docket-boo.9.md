---
id: docket-boo.9
title: "Home replaces the Board"
type: feature
status: closed
priority: 2
parent: docket-boo
blocked_by: ["docket-boo.4","docket-boo.7","docket-boo.8"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-29
close_reason: "Merged in #680: Home replaces the Board; Graph's Epic status menu"
---

## For you
Home is the first tab, and the Board is gone.

## Why now
Two overview tabs would give two answers to the same question.

## Touches
- The ticket tabs
- The Board, its epic map, filters and lanes, which are removed
- The README

## Leaves alone
- List, Backlog, Timeline and Graph, which keeps the epic filters

## How to check
Open docket: Home comes up first and there is no Board. Click the stuck count in the footer: it opens Home at the top.

## Risk or cost
Medium. There is no switch back, so it waits until the rest of Home works.

## Visual change
Yes

## Details
Decisions 9, 28, 33, 34 and 37.

- [ ] The agents' `board` command opens Home
- [ ] Someone whose last tab was the Board gets Home
- [ ] Graph's filters and shared epic still work without the Board
- [ ] Opening Home for all projects is no slower than the saved Board time (check 9)
- [ ] All views agree on every open ticket (check 1)
- [ ] README and the Board parts of the main docket spec describe Home

Spec: docket `docs/specs/home.md`. Design pack: docket `docs/specs/home.design.md`. Both approved in docket-q-db6e47c0565b684f; this breakdown in docket-q-0ef0f70a6ef8a409. Mockup: layout B, picked in docket-q-60d972c9905a2085.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
