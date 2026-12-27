---
id: docket-ivk
title: "Publish leaves gates.json out of the change documents, like loop.md and gate logs"
type: chore
status: closed
priority: 4
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-26
close_reason: "Publish leaves gates.json out of the change documents; merged in #622"
stage: "end"
---

## For you
A build's gates.json never rides its pull request, the same as loop.md, evidence and gate-fail logs.

## Why now
The skills coordinator found (sk-4v2.2) that `publish_document` in `crates/docket-core/src/pull/merge_types/gate_carry.rs` (about lines 40-49) excludes evidence, loop.md and gate-fail-*.log but not gates.json. Harmless today, since sync-main adds gates.json to each checkout's info/exclude.

## Touches
- The change-document filter in gate_carry.rs and its test

## Leaves alone
- Which documents publish adds

## How to check
A test: a build folder with gates.json publishes without it.

## Risk or cost
Tiny.

## Visual change
No

## Notes
- 2026-12-26 docket: Backlog: Created without an approved epic
- 2026-12-26 user: Publish attempt 3 failed on the same flaky gate_locks test (live_orphaned_holder_is_resolved_via_proc_fd) that docket-cfm fixes. Publish again after docket-cfm merges; no more retries before then.
