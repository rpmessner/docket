---
id: docket-40o
title: "Read recorded pulls from the work branch, not the main checkout's HEAD"
type: bug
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
close_reason: "Merged as pull request 395."
stage: "end"
---

## For you
For a project whose work branch isn't its default (say production and staging), docket reads recorded-pulls.txt from the main checkout's HEAD. A record committed on staging drops out of view once the main checkout goes back to production, and that project's pull requests then show as unrecorded.
## How to check
Record a pull on staging, switch the main checkout to production: the pull still shows as recorded and stays approvable. Linked projects behave as before.
## Visual change
No

## Notes
- From docket-nu9's report (finding 1). Suggested fix: read refs/heads/<work branch>:recorded-pulls.txt for unlinked work-branch projects.
- 2026-12-19 docket: Backlog: Created without an approved epic
