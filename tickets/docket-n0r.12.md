---
id: docket-n0r.12
title: "docket contract declares started_by in launcher_fields for ready --go"
type: bug
status: in_progress
priority: 2
parent: docket-n0r
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: null
close_reason: null
stage: "review"
---

## For you
`docket contract --json` lists `started_by` among the `ready --go` fields, so the skills contract test accepts the field docket-n0r.4 added, and go-state can list tickets started by settings (sk-04s.7).

## How to check
A test: `docket contract --json` has `started_by` in `launcher_fields["ready --go"]`, and every field `docket ready --go --json` can emit is declared there.

## Visual change
No
