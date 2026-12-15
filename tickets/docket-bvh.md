---
id: docket-bvh
title: "Design picture viewer: switching back to the first option does nothing"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-u7y"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Option switch in the design viewer keeps the change and side; the reported dead button was the switch landing on an identical copied Before. Two rendered regression tests; gate 0."
---

## For you
In the picture viewer on a design question, clicking the first option's button after looking at the second one takes you back, every time.

## Why now
You reported it on 2026-12-14 while re-picking designs: click a picture, click the other option's button (works), click the first option's button (nothing happens). It is split out of docket-u7y so the fix does not wait: docket-u7y is marked as a design change, and the launcher refuses to start any design-marked ticket until you have picked a mockup, which also blocks this part that changes nothing you see.

## Touches
- A rendered test that reproduces it as you did it: open a picture, switch option, switch back, five times, with and without the question file being re-read in between, in Single and Paired, and from "View N images"
- The cause, once found, in the design question viewer code
- If a click ever cannot be honoured, a line saying why, in the existing error style

## Leaves alone
- How options and pictures are stored, the card layout, and everything else in docket-u7y (a shared Before, like-for-like pairs)
- Approval: a pick still approves exactly one proposal

## How to check
The new test fails before the fix and passes after. Once installed: open a design question's picture, switch options back and forth several times; the picture changes on every click.

## Risk or cost
Not reproduced yet; one guess is that a click is dropped after the question file is re-read. If no test variant fails, the build reports what it tried and changes nothing.

## Visual change
No

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
