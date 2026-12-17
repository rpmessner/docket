---
id: docket-f0l
title: "Waiting decision notices pile up and fail with too many open files"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-8i6.3"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 307 after the owner's Approve; installed and relaunched on the desktop at 4f201419."
---

## For you
When many decision notices are waiting, the window delivers them without running out of resources, and they stop piling up once a coordinator is reachable. Today, work_mac (at 1f3b796e) kept a backlog of deferred notices across window reloads while a coordinator was live and reachable, and deliveries failed with "Too many open files (os error 24)".

## Why now
Reported by work_mac's docket session on 2026-12-17 after the Mac routing install. A backlog that never drains means notices you're owed never arrive, on any machine with enough waiting records.

## Touches
Pending notice delivery and retry in the window (`wake.rs` dispatch and the pending state): one Herdr snapshot shared per delivery round instead of one per waiting record, a bound on concurrent deliveries, and retry with backoff that survives a failed round without losing notices. A test with many waiting records and a low open-file limit.

## Leaves alone
Routing rules, which coordinator receives a notice, and the notice receipts' look.

## How to check
- Reproduce first: in a scratch HOME with a fake hc and a few hundred waiting notices, under `ulimit -n 256`, the current window hits os error 24 and the backlog persists across a reload.
- After the fix, the same setup delivers every notice once, to the live coordinator, and the backlog is empty after one or two rounds; no os error 24.
- A failed round keeps the notices waiting and retries later; nothing is dropped or duplicated.

## Risk or cost
Delivery is at-most-once today; batching must not turn into duplicates or drops. Medium.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
