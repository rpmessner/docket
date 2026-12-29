---
id: docket-nwi.45
title: "A ticket's slot wait keeps job design_round after its design pick is approved"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-22
closed: 2026-12-23
close_reason: "merged #560 as d1d3a1c422bf105c9dd77117cd6b3c0012752c4c"
stage: "end"
---

## For you
Once a design round ends and its pick is approved, the slot line waits for, and grants, the build, not another design round. The wait records stop naming design_round for that ticket.

## Why now
2026-12-22: the Mac checks session saw, on a work project's ticket, wait-history records still naming the job design_round after the round ended and the owner approved the design, while `docket ready --go` already showed the build pickup. A grant for the wrong job kind sends the coordinator the wrong launch.

## Touches
Paths: crates/docket-core/src/slots/reading.rs, crates/docket-core/src/slots/notice.rs, crates/docket-cli/src/output.rs

The job kind for a waiting ticket is fixed when it joins the line, and it is not recomputed when the ticket's pickup changes from needs_design (design round) to a build.

## Leaves alone
How a design round joins the line (docket-nwi.36); restarting a build that went away (docket-nwi.37); collision verdicts.

## How to check
- From wait-history fixtures: a ticket waits as design_round, then the round reports, the design question is answered, and the pick is approved. On the next read the ticket waits with the build job kind, and a grant names that kind.
- `docket ready --go` and `docket capacity --json` agree on the job for the ticket.
- `verify-slots` passes with the changed lifecycle.

## Risk or cost
Small: slot reading only.

## Visual change
No
