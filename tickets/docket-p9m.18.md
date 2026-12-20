---
id: docket-p9m.18
title: "Approval carry ignores the machine's Git system attributes"
type: bug
status: closed
priority: 1
parent: docket-p9m
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 427."
stage: "end"
---

## For you
A carried approval never depends on Git settings outside the repository: a merge that conflicts under Git's defaults always makes the approval stale, whatever the machine's system gitattributes say.

## Why now
docket-p9m.14's check found a counterexample in unchanged product code (decision 9 of the merge-strategy spec). With a system attributes file containing 'a.txt merge=union', the existing conflicting-merge fixture's re-merge comes out clean and the verdict is Allowed::Carried instead of Stale. GitGraph isolates repository and user attributes but still reads system ones.

## Touches
The carry check's Git environment (GitGraph): ignore system config and attributes (for example GIT_CONFIG_NOSYSTEM=1, GIT_ATTR_NOSYSTEM=1, and no core.attributesFile), so merge drivers can't come from the machine.

## Leaves alone
Carry rules themselves; what counts as a clean merge under Git's defaults.

## How to check
builds/docket-p9m.14/evidence/system-attributes-regression.patch plus the system-etc/gitattributes fixture, adapted to point Git's system attributes at that file (GIT_ATTR_NOSYSTEM unset, XDG/prefix sandbox): fails today with Carried, passes after the fix with Stale and NoCarry::Conflict. Existing carry tests still pass.

## Risk or cost
Small change, high value: carried approvals are a merge-approval path.

## Visual change
No

## Notes
