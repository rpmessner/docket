---
id: docket-n36
title: "revision_probe test reads the real main checkout's questions"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 421."
stage: "end"
---

## For you
A test stops depending on whatever questions are in your real docket checkout.

## Why now
docket-nwi.21's build found tests/revision_probe.rs 'silent_window_adds_at_most_the_probe_bound' runs docket ready against the main checkout's .git/docket/questions. A build on an older base failed the gate when real review questions appeared there.

## Touches
That test's setup: a sandboxed repo and question store.

## Leaves alone
The probe behaviour it checks.

## How to check
The test passes with an empty, a malformed and a future-kind question store in the real checkout, and never reads outside its sandbox.

## Risk or cost
Small, test-only.

## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
