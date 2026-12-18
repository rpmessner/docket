---
id: docket-xg4.9
title: "List rows: drop the repeated status and per-row check"
type: bug
status: closed
priority: 2
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 342."
---

## For you
In split view each List row shows status twice (dot and word) plus a check even when the Approved filter is on, so titles truncate at about 30 characters (capture 03). Full width (capture 12) leaves a wide gap with nothing guiding the eye from title to columns. Neon critique F15 in notes/2026-12-17-audit-neon-design-critique.md.

## How to check
Split List shows longer titles with status once; full-width rows stay easy to follow across.

## Visual change
Yes

## Notes
- 2026-12-17 user: Owner answered docket-q-47ba34309963dc9a: Keep the check. Build Pill by the ID, but keep the per-row ✓ beside the status pill on rows with Go only, and keep the header legend.
