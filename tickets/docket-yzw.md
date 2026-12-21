---
id: docket-yzw
title: "A ticket only mentioned in another pull request's body counts as in review"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 377."
---

## For you
An approved ticket whose ID appears in another open pull request's body only as a mention, not as that pull request's work, is counted as in review. It stays out of next and isn't started, even with Go and free slots, until that pull request merges. Seen on another machine's project; a second ticket waited the same way.
## Why now
Go means build; a passing mention shouldn't park approved work.
## Touches
How docket maps open pull requests to tickets (pickup and next, stalled's in review, the window's wake and board). A pull request's tickets are its branch ticket and the explicit Tickets: line in its body, not any ID in the text.
## Leaves alone
Pull requests whose branch or Tickets: line names the ticket.
## How to check
In a scratch repo with a fake gh: a pull request whose body mentions ticket B in prose but whose branch and Tickets: line name A leaves B ready and in next; listing B on its Tickets: line still marks B in review.
## Risk or cost
Small; narrows a match.
## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
