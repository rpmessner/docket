---
id: docket-boo.14
title: "A failed lookup of another project's blocker never makes a ticket stalled or ready"
type: bug
status: closed
priority: 2
parent: docket-boo
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-27
closed: 2026-12-28
close_reason: "Merged in #652: a failed lookup of another project's blocker keeps the ticket blocked"
stage: "publish"
---

## For you
A ticket blocked by another project's open ticket stays blocked, or shows as unknown, when docket can't read that project for a moment. It never shows as stalled.

## Why now
Dotfiles saw the Stop hook list dot-uef.6 to .9 as stalled. Each is blocked only by open skills tickets (sk-ax0.1 to .5). A moment later, `docket stalled --json` from the same checkout marked all four blocked_by. The flip is transient: likely a failed or timed-out lookup of the skills checkout, while it's busy, counted as a cleared blocker. False stall alerts send coordinators to tickets that are fine.

## Touches
- How the ticket state and `docket stalled`/`ready` resolve a foreign blocker when the lookup errors or times out.
- `docket check`'s `foreign_blockers[].error`, which already carries the failure: reuse it.

## Leaves alone
Local blockers, and how foreign projects are found.

## How to check
- First reproduce it: a test with a foreign project whose lookup fails (unreadable or locked checkout).
- The dependent ticket comes back as blocked_by, or as an explicit unknown kind with the error, in `stalled --json` and `ready --json`. It never comes back as stalled or ready.
- A successful lookup of a closed blocker still clears it.

## Risk or cost
Low. Part of the consumer contract if it adds an unknown kind.

## Visual change
No

## Notes
- 2026-12-27 docket: Backlog: Deferred by request
