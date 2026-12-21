---
id: docket-4kb.21
title: "Pull requests tab: the ones you can act on come first"
type: feature
status: closed
priority: 1
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 246 merged into the integration branch at 7a92c8a; its branch contained the tip and the publish gate exited 0; installed and the window relaunched"
---

## For you

In Decisions → Pull requests, the pull requests you can act on now are at the top: those ready for your Approve first, then those where Send back is the available action. Below them, in a quieter group, the ones that are waiting on something else: pictures still being checked, a conflict or failing check, already approved and waiting to merge, sent back and waiting for a fix.

## Why now

On 2026-12-15 you wrote: "in the prs tab, we should prioritize those we can take action on to the top".

## Touches

The order of cards and rows in the Pull requests tab, per project and under All projects, and the tab count if it should count only the ones you can act on (to decide in the build: say which and why).

## Leaves alone

What each card shows and its buttons (docket-4kb.13). When approving is allowed. The checklist.

## How to check

A test with one pull request in every state: the order is ready to approve, then other actions for you, then waiting; within a group, oldest first. A pull request that becomes ready moves up without the list jumping under the pointer mid-click. A capture at 658 and 1198 with six made-up pull requests in mixed states.

## Risk or cost

A card moving while you reach for it: reorder only on refresh or when the pointer is not over the list.

## Visual change

No

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
