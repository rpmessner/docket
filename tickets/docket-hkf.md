---
id: docket-hkf
title: "Coordinator test flakes with Text file busy"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 279 at d69ef956; 0 of 100 runs failed after (2 of 50 before); tests only."
---

## For you
The gate sometimes fails tests::coordinators::global_coverage_does_not_grant_project_focus with 'Text file busy' (ETXTBSY) at crates/docket-cli/tests/tests/coordinators.rs:34, which makes a publish fail for no reason in the change.

## How to check
The test helper that writes a fake hc script must close the file before any test can run it (write to a temp name, close, then rename, or use a single shared fixture written once). Run the remote test binary 50 times in a loop under RUST_TEST_THREADS=3 with no failure.

## Visual change
No

## Details
Seen 2026-12-17 in the publish gate for docket-lqi.5 (builds/docket-lqi.5/gate-fail-2.log); the test passes alone on the integration tip 81d862c.

## Notes
- 2026-12-16 docket: Backlog: Created without an approved epic
