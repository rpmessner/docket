---
id: docket-e7x.11
title: "Command to remove an old machine from the enrolled list"
type: task
status: closed
priority: 3
parent: docket-e7x
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-24
closed: 2026-12-24
close_reason: "merged #584 as d887b5ae7989afb3227681cb78c09844f4c84a56"
stage: "end"
---

## For you
One command removes a machine that no longer checks in from docket's list.

## Why now
The Mac was enrolled under three names while its setup was being fixed. The two old names stayed in the list as stale. On 2026-12-24 the owner asked for them to go. Docket has no command for it, so owner chat edited `checkins.json` by hand under its lock and kept a copy beside it.

## Touches
- `crates/docket-core/src/checkins.rs`: remove one entry under the same lock and atomic write as `record_in`.
- `crates/docket-cli/src/checkins.rs`: the command, next to `docket updater check-ins`.
- README, beside the revoke instructions.

## Leaves alone
Enrollment on the machine itself, and the window. A machine that is still enrolled returns at its next check-in, and the command should say so.

## How to check
- Removing a stale name leaves the other machines unchanged.
- A machine that checked in within the stale limit is refused.
- An unknown name fails with a clear message. Names that differ only by case are treated as different machines.
- A check-in arriving at the same moment is not lost.

## Risk or cost
Low.

## Visual change
No
