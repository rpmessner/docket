---
id: docket-q9m.1
title: "Asking the owner reuses an open matching ask, under the checkout lock"
type: task
status: closed
priority: 2
parent: docket-q9m
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-26
close_reason: "question new and step create reuse an open matching ask, with opt-in --one-ask; merged in #623"
stage: "end"
---

## For you
Filing a question or a step for the owner never makes a second record for the same ask. Docket finds the open one and reuses it, even when two sessions file at once.

## Why now
Row 1 of sk-hcd. Today ask.py does this: `pending`, `same_ask`, `file_or_reuse` and the checkout lock (skills `dispatch/scripts/ask.py`, lines 165-297). It also releases a hold when a new ask replaces it. Dotfiles' guards need the verb names (condition 1). Each move runs as one chain: docket ships the command, dotfiles' guards accept both forms, foreman and skills switch their callers and leave a forwarding script with the same output, dotfiles drops the old name, and skills deletes the forwarder.

## Touches
- `docket question new` and `docket step create`: a reuse rule that matches ask.py's, the checkout lock, and releasing the replaced hold
- `docket contract --json`: publishes the verb names and flags for the dotfiles guards

## Leaves alone
- The question and step formats
- ask.py itself, which skills switches and deletes

## How to check
Tests: filing the same ask twice returns the first record; two sessions filing at once make one record; a new ask on a held ticket releases the hold. `docket contract --json` lists the verbs.

## Risk or cost
Small. Matching must follow ask.py exactly, or the switch files duplicates.

## Visual change
No

## Notes
- 2026-12-26 docket: Backlog: Created without an approved epic
- 2026-12-26 user: Reviewed; publish waits for docket-cfm, which fixes the gate_locks test (live_orphaned_holder_is_resolved_via_proc_fd) that failed the docket-ivk and docket-n0r.12 publishes. Coordinator stopped the queued publish to save gate time; republish after docket-cfm merges.
