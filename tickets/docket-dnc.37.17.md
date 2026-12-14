---
id: docket-dnc.37.17
title: "Answered questions: a history you can scan, after a design pass"
type: feature
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Answered tab built on the owner's pick (docket-q-69e2c2b49ea2d6da); merged in pull request 85."
---

Owner request 2026-12-13: 'the answered list is starting to get long and unwieldy, maybe a better way to scan through old questions with a design pass'.

Design first: variants on fixtures for the owner to choose from, then build the chosen one.

## Acceptance
- [ ] Design pass: two or three variants of how answered questions are shown, built from the window's real components on a fixture with at least sixty answered questions across kinds (merge approvals, choices, confirms, written answers), critiqued with the ux-critique lenses, put to the owner as captures with a recommendation.
- [ ] The chosen variant is built: the open questions stay first and uncluttered; old answers can be scanned quickly (one line each: when, title, the answer in a few words, ticket), found (filter by text, kind, ticket), and opened in full with Reopen where it exists today.
- [ ] Merge approvals, which are most of the list, do not drown the real decisions.
- [ ] Long histories stay fast (no layout of every row) and keep their scroll position across reloads and history navigation.
- [ ] Empty and no-match states have copy.
