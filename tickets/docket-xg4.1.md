---
id: docket-xg4.1
title: "Graph nodes show \"Approved vi...\" instead of the ticket ID"
type: bug
status: closed
priority: 1
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 340."
---

## For you
On the Graph for docket-lqi (capture 04, 35% zoom) the two last nodes in the first column render "Approved vi..." where every other node shows its ticket ID. A node must always lead with its ID. Neon critique F5 in notes/2026-12-17-audit-neon-design-critique.md.

## How to check
Open Graph on an epic whose children include tickets approved through the epic: every node shows its ticket ID.

## Visual change
No

## Notes
- 2026-12-17 user: Owner picked 'Hide labels when zoomed out' (docket-q-98240eae5a86b93f); matches the committed build.
