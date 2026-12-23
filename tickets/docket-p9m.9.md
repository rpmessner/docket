---
id: docket-p9m.9
title: "Epic work-branch record, warnings and release branches"
type: task
status: closed
priority: 2
parent: docket-p9m
blocked_by: ["docket-p9m.8"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Duplicate of docket-p9m.11, created twice by a shell quoting slip."
---

## For you
docket tells you when an epic branch should go back to main (epic closed, end reached, or 3 days behind) and stays out of release branches like staging.

## Why now
Merge-strategy spec (docs/specs/merge-strategy.md, design pack beside it), accepted in docket-q-07c4dc907d74a354; breakdown approved in docket-q-d8480292c2152481.

## Touches
docket.toml keys work_branch_epic, work_branch_until, release_branches; docket branch --json; docket check warnings; verdict reason release_branch; records-only merges into the default branch; docs/coordinator.md and README lines.

## Leaves alone
The window; GitHub settings; any agent merge into a release branch.

## How to check
Fixture repos: a work branch whose epic closed warns the same day; 3 days behind warns; no epic recorded warns; a declared release branch never warns and its pull request answers release_branch; records_merge applies to pull requests into main when main is the work branch.

## Risk or cost
Medium: warnings only, except release_branch and records-only into main.

## Visual change
No

## Details
Spec decisions 2, 4, 13 (release_branch), 14 step 2, 18 to 21 and the epic work-branch lifecycle table with its rules; acceptance check Branch warnings. Free-text end conditions are refused. '3 days behind' is the oldest main first-parent commit the branch lacks being older than 72 h, from cached origin refs, no fetch. One work branch per repo. Replay check: on docket's history the old branch would have warned on 12-14.

## Notes
