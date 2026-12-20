---
id: docket-nwi.27
title: "A build first seen idle keeps its slot if the same turn turns out to be working"
type: bug
status: closed
priority: 1
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 456."
stage: "end"
---

## For you
docket never runs more builds than your build limit. Today a build seen idle at startup can lose its slot to another ticket while it is in fact working, so two builds run on one slot.

## Why now
docket-nwi.15's formal check found it on 9d4c274f (after nwi.25's fix): total 1; Apple's granted build is seen idle on turn 0 and logged started, then freed; the reader grants Pear. Apple's same turn then reports working and is logged continued:true with no grant. Two concurrent capacity readers both see Apple running while Pear still holds its live grant. The idle-launch accounting comes from docket-nwi.23/.24.

## Touches
The slot accounting for a build's first turn (idle at startup, then working in the same turn).

## Leaves alone
Slot ranking, grant kinds, nwi.25's self-fix rule.

## How to check
nwi.15's red test (its evidence under builds/docket-nwi.15/) fails on 9d4c274f and passes with the fix; the other slot tests still pass.

## Risk or cost
Medium: slot allocation for every project on this machine.

## Visual change
No

## Notes
