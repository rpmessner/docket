---
id: docket-n0r.12
title: "docket contract declares started_by in launcher_fields for ready --go"
type: bug
status: closed
priority: 2
parent: docket-n0r
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-26
close_reason: "docket contract declares started_by and every ready --go field; merged in #621"
stage: "end"
---

## For you
`docket contract --json` lists `started_by` among the `ready --go` fields, so the skills contract test accepts the field docket-n0r.4 added, and go-state can list tickets started by settings (sk-04s.7).

## How to check
A test: `docket contract --json` has `started_by` in `launcher_fields["ready --go"]`, and every field `docket ready --go --json` can emit is declared there.

## Visual change
No

## Notes
- 2026-12-26 user: Reviewed; publish waits for docket-cfm, which fixes the gate_locks test (live_orphaned_holder_is_resolved_via_proc_fd) that failed the docket-ivk and docket-n0r.12 publishes. Coordinator stopped the queued publish to save gate time; republish after docket-cfm merges.
