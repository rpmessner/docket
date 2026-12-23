---
id: docket-p9m.19.14
title: "A records pull request that only carries tickets/ blocks code builds as an unknown footprint"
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
close_reason: "Merged in #524: records never collide, and open pull requests use the forge's file list for their footprint"
stage: "end"
---

## For you
Publishing ticket records (a pull request that only changes tickets/) no longer stops an unrelated code build from getting a slot.

## Why now
2026-12-22, from the foreman coordinator. After installing main 789724f3, fm-0v5.8 (Go, job new) gets no grant. Its collision verdict is unknown_footprint, candidate true, with blocker rpmessner/foreman#23 at 71eca6b. That pull request is a records PR: six files, all under tickets/ (fm-0v5.8.md, fm-0v5.10.md, fm-0v5.11.md, fm-0v5.12.md, fm-0v5.20.md, fm-0v5.md). Its footprint is fully known and touches no code, yet it counts as unknown and blocks.

## Touches
The collision footprint for open pull requests: treat the forge's changed-file list as a known footprint. A tickets/-only footprint can't overlap a code build's paths. Possibly the records-only classification that the merge guard already uses (records_only).

## Leaves alone
Code-path overlaps; unknown footprints for builds with no commits yet.

## How to check
- A fixture with an open tickets/-only pull request and a Go code build: the build is granted, with no unknown_footprint verdict.
- A code PR that overlaps still blocks.

## Risk or cost
Low to medium; check it with verify-collisions.

## Visual change
No

## Notes
- 2026-12-22 user: 2026-12-22 coordinator t5cg: owner answered docket-q-98bfa5d04f8c8b4a: Records never collide. tickets/ and builds/ paths are left out of collision checks entirely; sent to the build as its second commit.
