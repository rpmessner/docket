---
id: docket-5tz
title: "A pull request that merely mentions a ticket hides it from Stalled"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 409."
stage: "end"
---

## For you
A ticket only counts as "in review" when a pull request is really for it (its branch, title or changed ticket files name it), not when another pull request's description merely mentions it. Such tickets stop vanishing from Stalled.

## How to check
Reproduce first: open a pull request whose body mentions a waiting Go ticket's ID; today that ticket disappears from Stalled and shows as in review (found by reading pulls.rs ticket_reviews, which reads branch, title and body, feeding go/pickup.rs). After the fix it stays in Stalled; a pull request with the ID in its branch or title still marks it in review. A window test covers the body-only mention.

## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
