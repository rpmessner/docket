---
id: docket-2ht.3
title: "Updater polls the desktop receipt over the Herdr route"
type: feature
status: closed
priority: 2
parent: docket-2ht
blocked_by: ["docket-2ht.1","docket-2ht.2","docket-2ht.4"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 334."
---

## For you
Check at login, wake, reconnect and every five minutes while online, over the existing viewer-to-desktop Herdr route, with no running window needed. Pin the enrolled desktop and official source; accept only a newer generation; verify the SHA against published integration history; reject malformed, conflicting or replayed receipts; take no commands, URLs or paths from the receipt. Offline: keep the last working version and catch up to the latest receipt, not every missed merge.

## Why now
Part of docket-2ht (owner Go 2026-12-17 via docket-q-6ac977c77ae0d7dc). Spec: docs/specs/bootstrap.md, decisions 5-7, merged in pull requests 303 and 317.

## Touches
The updater's schedule per platform (user-level, no root) and the receipt read.

## Leaves alone
The update indicator's look (docket-iim, Pill picked); other parts of the epic.

## How to check
Fixtures: newer, same, older, replayed and malformed receipts; an unknown receipt format stops activation and reports an incompatible updater; offline catch-up across two installs converges on the latest.

## Risk or cost
Runs new code automatically on other machines; keep every step reversible and verified.

## Visual change
No

## Notes
- 2026-12-17 user: 2026-12-17 coordinator: depends on docket-2ht.4 (enrollment): the schedule must register through enrollment.grant(update_root()), withdraw jobs when the grant is absent and start a fresh worker per token, so it can't run on a machine the owner didn't enroll.
