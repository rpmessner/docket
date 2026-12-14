---
id: docket-gsm
title: "Window test gh_failures_are_bounded_and_redacted depends on a 300 ms timing and fails under load"
type: bug
status: deferred
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-gjv
labels: []
created: 2026-12-14
closed: null
close_reason: null
---

## What happens
Seen twice on 2026-12-14 while reproducing docket-gjv under heavy load (three window suites at once): `pulls::tests::gh_failures_are_bounded_and_redacted` at `pulls/tests.rs:338` returned `GitHub timed out` where it expects `Sign in with gh auth login`, because its fixture has 300 ms to answer. It passed on every unloaded run.

## Acceptance
- [ ] The test no longer depends on wall-clock time (inject the deadline or the clock), or the report shows why it must
- [ ] Reproduced without loading the shared machine (for example by shrinking the budget in a scratch run)
