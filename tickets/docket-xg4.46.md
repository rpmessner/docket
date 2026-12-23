---
id: docket-xg4.46
title: "PRs for a brand-new screen can't publish: the check demands a Before picture"
type: bug
status: closed
priority: 1
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-21
close_reason: "Pull requests accept a new screen: a Before cell may say new, and the Pictures list shows it with a New label. Merged as pull request 504 at the approved head."
stage: "end"
---

## For you
A pull request for a brand-new screen can't publish: docket's PR check demands a Before picture for every pictured change, even where the approved design has none because the screen didn't exist. The phone inbox (docket-1ph.4) is gated and ready but stuck on this.

## How to check
A PR body whose Visual change rows mark Before as new (no picture), for changes whose approved design option has no before, passes `docket pull check-body` and the window's design review; the same body for a change whose approved option has a before still reports "Before: missing". docket-1ph.4 publishes.

## Visual change
No

## Details
`crates/docket-core/src/design_review.rs` (around the `["Before", "After"]` loop) reports "missing" for an empty Before cell unconditionally. Design questions allow a change with no before (`{"B":{"badge":{"after":"red"}}}`), and dispatch's closeout manifest accepts `"before": "new"`, so closeout builds a body docket then refuses (seen 2026-12-21 at push: "docket-1ph.4/queue: Before: missing" for all seven changes). Accept an explicitly new Before only when the approved proposal's change has no before, and keep the locked approval recheck covering every side that exists.

## Notes
- 2026-12-21 user: 2026-12-21 coordinator t5cg: the build found that accepting a new Before makes after-only rows vanish from the Change list (it pairs images and counts images/2, from pull request 492). Scope extended: rows and counts come from changes; how an after-only row looks goes to the owner as pictures (New label / After only) before merge. Ticket marked design; Visual change is now Yes.
