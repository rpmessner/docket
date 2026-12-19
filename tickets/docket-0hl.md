---
id: docket-0hl
title: "Advance verify-merge's Sync line over the hook and guard changes since 0ffa5fe"
type: chore
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-nu9"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 394."
stage: "end"
---

## For you
verify-merge's Sync line still names docket 0ffa5fe, hooks a89237c and guard 4f8724c. The hooks (now af09ecf) and the guard (now 911f437) have moved since then, and nu9 checked only its own cases. Review the changes in between with /maintain-formal-verification-skill, then advance the line.
## How to check
verify-merge passes at the new Sync commits, and the deliberate prefix weakening still fails it.
## Visual change
No

## Notes
- From docket-nu9's report (finding 2).
- 2026-12-19 docket: Backlog: Created without an approved epic
