---
id: docket-qd0
title: "docket pull show --json exposes the owner's approval time"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-17
close_reason: "Merged as pull request 293 (owner approved; after dotfiles dot-td7 went live); installing."
---

## For you
The skills merge queue (sk-3bm) orders approved pull requests by when you approved them. docket pull show --json gives no time, so the skills script reads the time from the local owner receipt directly. This adds the approval time to docket pull show --json as a supported field, so other tools stop reading docket's private files.

## Why now
The skills merge queue needs it today and works around it by reading a private file.

## Touches
docket pull show --json output and its test.

## Leaves alone
Approval rules and records; the window.

## How to check
docket pull show URL --json includes approved_at (RFC 3339, the time of the approval that matches the live head) when approved, and null otherwise; existing fields stay compatible; a test pins it.

## Risk or cost
Small; a new optional field.

## Visual change
No

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
- 2026-12-16 user: 2026-12-17: the dotfiles merge guard requires exactly five keys today (merge-approval.py line 62); dot-td7 (dotfiles, needs the owner's Go) makes it accept approved_at. docket-qd0 merges only after dot-td7 is live.
