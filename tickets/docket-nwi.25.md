---
id: docket-nwi.25
title: "A self-started fix round keeps its slot while its pull request is open"
type: bug
status: closed
priority: 1
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 430."
stage: "end"
---

## For you
The build limit holds when a coordinator runs a fix round itself: a self-started round on a ticket whose pull request is already open keeps its slot until it reports or releases, so another project isn't granted on top of it.

## Why now
docket-nwi.15's check found the counterexample (build-slots decision 19). With total 1: slot ask apple fix_round grants Apple; slot self apple returns running; the next capacity read marks Apple done because its pickup is InReview (crates/docket-cli/src/slots.rs ~370-376) and grants Pear, so 1 running + 1 granted > 1.

## Touches
How a capacity read decides a granted or self-started finishing job is done: an open pull request alone isn't done for a fix round in progress; done needs the round's report or a release.

## Leaves alone
New builds and design rounds; nwi.23 and nwi.24's matching rules.

## How to check
Apply builds/docket-nwi.15/evidence/self-fix-slot.patch: a_self_fix_holds_its_slot_while_the_original_pull_is_open fails today with 1+1>1 and passes after the fix; existing slot tests still pass.

## Risk or cost
Small, but on every project's slot allocation.

## Visual change
No

## Notes
