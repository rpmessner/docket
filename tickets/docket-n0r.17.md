---
id: docket-n0r.17
title: "Skipped-review recheck follows the ticket's own approval rule"
type: bug
status: closed
priority: 2
parent: docket-n0r
blocked_by: ["docket-n0r.7"]
related: []
supersedes: []
discovered_from: docket-n0r.7
labels: []
created: 2026-12-27
closed: 2026-12-28
close_reason: "Merged in #650"
---

## For you
When a ticket has its own approval rule, the check that a review was skipped uses the same rule the rest of docket uses for that ticket.

## Why now
docket-n0r.7 (ticket rules) found that `Store::review_skipped` in `crates/docket-core/src/pull/receipt/store.rs` rechecks a skipped review against the project's factory rule, not the ticket's effective rule that `repo rules` uses. When the two differ, the recheck can disagree about whether Review applies. It was left unchanged and fail-closed in n0r.7's merge round.

## Touches
- The skipped-review recheck in the receipt store.

## Leaves alone
- The ticket-rule store and the settings screen.

## How to check
Tests at the pinned head, for a ticket rule that is stricter than the project and one that is looser: the recheck agrees with `repo rules` in both, and an owner-only loosening still needs the owner.

## Risk or cost
Merge policy: run the verify-merge gates.

## Visual change
No
