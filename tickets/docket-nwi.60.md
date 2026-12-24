---
id: docket-nwi.60
title: "Slot history grows 60-70k collision lines a day at about 3 KB each"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: docket-nwi.57
labels: []
created: 2026-12-23
closed: 2026-12-24
close_reason: "merged #582 as cd061c8550819ac60a1efd56a0e202168a11aff2"
stage: "end"
---

## For you
The slot history stops growing by tens of megabytes a day, so it stays cheap to read and back up.

## Why now
docket-nwi.57 (2026-12-23) found 98% of `wait-history.jsonl` lines are `collision` events at about 2.9 KB each (full verdict with about 35 sibling blockers and footprint paths), written whenever any sibling head moves: 60-70k a day, about 15 MB per 2.5 hours. Reads now thin superseded observations, and the derived checkpoint (about 71 MB) is rewritten every 4 MiB of growth, so the write rate is now the cost.

## Touches
The collision event writer in `crates/docket-core/src/slots/` and what a replay needs from each line (see `slots/history/summary.rs`): write superseded detail smaller, for example blockers as sources only, or skip lines whose verdict did not change.

## Leaves alone
Existing lines (never delete or rewrite old history without keeping a copy) and slot decisions.

## How to check
- A day of normal builds grows the history by a small fraction of today.
- Replay results and verify-slots are unchanged.

## Risk or cost
Medium: replay identifies grants by line number, so line count changes must not shift what replay sees.

## Visual change
No

## Notes
- 2026-12-24 issue-chat: Owner choice for docket-q-bcfbac891d255831, said in issue-chat 2026-12-24: "yes, let us choose c+" (apostrophe expanded). The question offers only A and B and is still open; only the owner can answer it. C+ as described to the owner: write a collision line when a field replay reads changes, or the verdict kind, start permission or set of blocking sources changes, with blockers stored as sources only. A brief unavailable_roster spell is not a change: compare with the last real verdict, and log unavailable once if it lasts (5 minutes suggested). Logging only; slot decisions stay the same. Measured on the last 20,000 history lines (about 12 hours, 15,868 with a verdict): about 81% are flips between unavailable_roster and a real verdict, always with pull_roster missing; about 8% change only blocker heads or paths. Simulated lines and bytes saved: today 15,832 and 0%; B 13,452 and 56%; A 651 and 97%; C+ 2,223 and 90%. The C+ figure omits nearly all unavailable spells; logging long ones adds at most roughly 1,000 lines. Likely but unproven cause of the flips: concurrent readers, where current_rosters or git::snapshot discards an older roster. Known loss: blocker paths are no longer logged, though decision 7 in docs/specs/collision.md asks for overlapping paths.
