---
id: docket-p9m.19.15
title: "Carrying a ticket's file in a records pull request marks the ticket in review and stalls its next build"
type: bug
status: closed
priority: 2
parent: docket-p9m.19
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-22
closed: 2026-12-22
close_reason: "Merged in #522: a records pull request no longer marks the tickets it carries as in review"
stage: "end"
---

## For you
Publishing ticket records doesn't put those tickets 'in review'. A ticket whose file merely rides a records pull request can still be granted and built.

## Why now
2026-12-22, from the foreman coordinator. After records PR rpmessner/foreman#23 (tickets/ only) opened, docket ready --go reports fm-0v5.8's pickup as in_review, because its ticket file is in that PR. Publishing records therefore blocks the next build of every ticket it carries until the owner approves the records PR. The coordinator is now launching nothing for fm-0v5.8.

## Touches
The pickup projection that maps an open pull request to in_review: count a pull request as a ticket's review only when it is that ticket's build PR (its branch or Tickets: line), not when it only carries tickets/<id>.md.

## Leaves alone
Build pull requests; the merge guard's records_only rules.

## How to check
- A fixture where a records PR carries tickets/A.md: A's pickup isn't in_review, and A can be granted.
- A's own build PR still makes it in_review.

## Risk or cost
Low.

## Visual change
No
