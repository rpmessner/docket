---
id: docket-lqi.22
title: "Mac test job: remaining failures after the parked slices (flaky idle-cost test, temp-folder path tests, wake tests)"
type: bug
status: closed
priority: 2
parent: docket-lqi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Mac test assumptions fixed (fixtures, portable tools, wake waits); one fully green hosted Mac run at 28696d2 (613 tests, 0 failures) accepted in place of three after the owner asked for less hosted compute; Linux gate 0."
---

## Seen on the hosted Mac (macos-15), 2026-12-14, runs 49447199454 (headless fixtures) and siblings
- Platform: `mac_watch::tests::idle_cost` fails on 6 of 8 branch runs and passes on 2 (same code): it asserts on CPU or memory of an idle minute on a shared runner. A test that depends on the runner being quiet must not gate anything: make it report, or bound it by something the runner cannot disturb.
- CLI without the window: 7 tests in `crates/docket-cli/tests/documents.rs` on every branch, including the shared-folders slice. Causes seen: the Mac temp folder is a symlink (`/var/folders` vs `/private/var/folders`) so path equality fails; one test writes a non-UTF-8 file name, which macOS refuses ("Illegal byte sequence").
- Window, with headless fixtures in (30 left of 327): document, evidence and drawer tests (need protected reads, docket-lqi.7), selection tests, and five `input_tests::wake::*` at `wake.rs:141`.

## What
Get each suite green on the hosted Mac once the parked slices are merged together, then docket-lqi.20 can make the job required.

## Acceptance
- [ ] Core, Platform, CLI and Window suites pass on the hosted Mac job three runs in a row
- [ ] No test asserts on runner load

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
