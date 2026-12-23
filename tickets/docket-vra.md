---
id: docket-vra
title: "A docket-core question test fails on macOS every run: the validated ticket snapshot is missed under /private/var"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-22
close_reason: "Merged in #519: questions reuse the ticket snapshot under a symlinked repo path"
stage: "end"
---

## For you
The full Mac check passes again: one docket-core test fails on macOS every time, so every Mac check since has read 8 of 9.

## How to check
On work_mac, `scripts/mac/check.sh --full` at the fixed head reports Core tests PASS, and `tests::question_list_uses_the_validated_ticket_snapshot` passes five runs out of five. On Linux the gate still passes. If the cause is a path spelling mismatch, a test that builds its repo under a symlinked temp folder fails before the fix on Linux too.

## Visual change
No

## Details
Reported 2026-12-21 by the work_mac checks session, full check at 87e8c8a9 in a scratch HOME: 1846 passed, 1 failed, 8 of 9 steps PASS.

`docket-core` `tests/questions.rs`, `tests::question_list_uses_the_validated_ticket_snapshot` panics at `questions.rs:59:47` on `Questions::list_for(&repo).unwrap()` with `Parse { path: "/private/var/folders/.../tickets/test-1.md", source: ParseError { field: "frontmatter", reason: "expected opening --- line" } }`. It fails 5 of 5 for the questions test binary and 5 of 5 alone.

The Mac session's guess, not verified: the temp folder is `/var/folders/...`, a symlink to `/private/var`. The path in the error is the canonical one, so `list_for` probably looks the ticket snapshot up under a different spelling than `Repository::load` stored, misses it, and reads the partly edited file again. The earlier `guard.rs:114` failure had the same `/private/var` shape.

If that is the cause it is a product bug, not only a test bug: any repo reached through a symlinked path would skip the validated snapshot.

## Notes
- 2026-12-21 docket: Backlog: Created without an approved epic
