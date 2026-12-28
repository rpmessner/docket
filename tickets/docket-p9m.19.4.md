---
id: docket-p9m.19.4
title: "Collisions: score one week without blocking builds"
type: task
status: closed
priority: 2
parent: docket-p9m.19
blocked_by: ["docket-p9m.19.1"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-27
close_reason: "Score-only week report done: docket 11.89, skills 19.26, dotfiles 0 conflict send-backs per 100 landed; all hypothetical waits censored. Full JSON in builds/docket-p9m.19.4/week-end.json."
stage: "end"
---

## For you
A one-week report, per project (docket, skills, dotfiles), of what collision checks would have done, while grants stay as they are today.

## Why now
Spec docs/specs/collision.md and its design pack (PR #459), approved in docket-q-18b3fc71b94b6f2b; breakdown approved in docket-q-6a572343102545e9. Full slice in builds/docket-p9m.19/report.md. (slice E).

## Touches
Turn on scoring for the three projects; at week's end report raw send-backs and distinct PRs, landed PRs, send-backs per 100 landed PRs, tip-merge share, hypothetical waits, idle capacity with other eligible work, unknowns and misses. Audit observed conflicts against the start-time verdict, and sample predicted waits against trial merges.

## Leaves alone
Grants, rank and merge policy. If the scoring rule or merge policy changes mid-week, split and rerun rather than compare unlike periods.

## How to check
The report exists with every measure above, missing data marked rather than zero, and the score-only week named as the comparison for enforcement.

## Risk or cost
Low: observation only. It takes a calendar week.

## Visual change
No

## Notes
- 2026-12-20 user: 2026-12-20 coordinator: week runs 2026-12-20 21:27 UTC to 2026-12-27 21:27 UTC for docket and skills; dotfiles from its first scored grant. Keep this ticket open after the PR merges: the coordinator runs the week-end command in builds/docket-p9m.19.4/report.md and closes it with that report.
- 2026-12-20 user: 2026-12-20 coordinator: merged as #470. Kept open on purpose: the coordinator runs the score-only week-end report for docket and skills (2026-12-20 21:27 UTC to 2026-12-27) and dotfiles from its first scored grant, with the command in report.md, then closes it.
- 2026-12-22 user: 2026-12-22 coordinator t5cg: once docket-nwi.44 is merged and installed, and before 2026-12-27T21:27Z, re-hold with: docket hold docket-p9m.19.4 --reason 'Wait for the score-only collision measurement week to end' --waits-on until:2026-12-27T21:27:00Z
- 2026-12-27 user: Week-end run 2026-12-28T00:13Z, pinned script b2752147 (no problems). Saved as builds/docket-p9m.19.4/week-end.json. Conflict send-backs per 100 landed: docket 17/143 = 11.89 (tip merge 78%), skills 26/135 = 19.26 (83%), dotfiles 0/25 = 0 (24%; window 12-21 to 12-28 from its first grant). Scored grants and starts: docket 378/400, skills 284/234, dotfiles 30/31. Hypothetical waits: none observed clear (all censored: 377, 298 and 29), so the wait savings can't be estimated from this week. The conflict audit has every send-back as an unknown outcome (17, 26 and 0) because no overlap was recorded at start. Earlier p9m.7 baseline: docket 6.45, skills 3.90, dotfiles 0 per 100. Both repos ran more send-backs per landing than that baseline during score-only.
