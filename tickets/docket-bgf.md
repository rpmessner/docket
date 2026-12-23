---
id: docket-bgf
title: "Other crates' test helpers write fake programs the racy way (Text file busy)"
type: bug
status: closed
priority: 3
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-1xt
labels: []
created: 2026-12-22
closed: 2026-12-23
close_reason: "merged #559 as 34fa92e0465761b91acd31264538f92f0a23f224"
stage: "end"
---

## For you
Three more test helpers write a fake program and run it the same way docket-1xt fixed in docket-platform, so they can fail with Text file busy (ETXTBSY) when tests run in parallel. A gate would fail for no reason in the change.

## Why now
2026-12-22, from docket-1xt's report: these writers were noticed but left alone, being outside that ticket's crate. None has been seen failing yet.

## Touches
- `crates/docket-cli/tests/jev.rs` (fake curl, op and `executable`)
- `crates/docket-window/src/pulls/tests.rs` (`stub`)
- `crates/docket-core/src/owner_ops/tests.rs` (fake forge)

## Leaves alone
What the tests check, and production code.

## How to check
Use docket-1xt's ordering: a child shell writes the file in a private directory, then mode 0700 and a rename into place. Share a helper only if the crates can depend on it cleanly. Loop each affected test filter 50 times under RUST_TEST_THREADS=3 before and after.

## Risk or cost
Small. Tests only.

## Visual change
No

## Notes
- 2026-12-22 docket: Backlog: Created without an approved epic
