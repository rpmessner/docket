---
id: docket-uj3
title: "Pull approval 1: read one approval record (validator, protected folders, live verdict), nothing switched yet"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-w6z"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Read-only v1 approval record: validator with named verdicts, both stores, live verdict under its own key in pull show --json; every never-pass case is a test; history round-trips; verify-merge 0 discrepancies; gate exits 0. Nothing switched. Cutover (slice 2) waits on the folder guards dot-ue4 and sk-gu6."
---

## What
The versioned validator for the single approval record, its protected storage for both kinds of repo, and a live `docket pull show <url>` verdict, behind a staged cutover: Approve still writes what it writes today.

## Acceptance
- [ ] The exact owner record for the exact URL and head passes in both stores
- [ ] Malformed, ambiguous, stale, unavailable, question-only and old records never pass
- [ ] History stays readable

## Blockers
docket-fq7 installed and both guard changes for it merged (dotfiles dot-la3, skills sk-l3n). New protected paths need the owner's approval in the file guard.

Spec: docs/specs/pull-approval.md (docket-w6z; owner decisions docket-q-88a102cd1dc3aebb, docket-q-cf8903288794d3be, docket-q-0aaf023751e6a369). Security-relevant: nothing may let a merge through without the owner's Approve for that exact pull request and version.

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
