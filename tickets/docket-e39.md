---
id: docket-e39
title: "Publish build records: fix 39 files outside the document layout"
type: chore
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "Build records published as pull request 381 (merged); out-of-layout files moved under evidence/."
---

## For you
About 1,000 local build records (briefs, reports, evidence pictures) get published to the repo again. Today they can't be: 39 older files under builds/ have names outside docket's document layout (design.html, findings.md, report-2.md, pr-main.md and the like), and the commit hook refuses the whole records commit.

## Why now
On 2026-12-19 the records pull request had to go out as tickets only (#380), because of these 39 files.

## Touches
The 39 files listed by `docket check` (the "not a document layout path" errors): rename each to its layout path (`docket doc path <kind> <ticket> --next`), move design.html and spare notes into the build's evidence/ folder if the layout allows it, or drop exact duplicates. Then publish the build records.

## Leaves alone
The document layout rules themselves.

## How to check
`docket check` reports no layout errors, and `closeout.py records` publishes the builds folder.

## Risk or cost
Small but wide: about 1,000 files. Review the picture list for anything that isn't made-up window data before publishing.

## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
