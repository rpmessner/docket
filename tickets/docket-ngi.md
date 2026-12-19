---
id: docket-ngi
title: "Shorten builds' wait on the shared gate lock"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 405."
stage: "end"
---

## For you
Every docket build runs its final gate under one shared lock (flock on scratchpad/gate.lock). In the newest builds the wait is 23% of wall time; the worst was 73 minutes (docket-iw7). Shorten it: a narrower lock, per-crate gates, or running gates side by side, with the wait measured before and after.
## Why now
Skills map sk-52z's Pi build baseline (skills notes/2026-12-19-research-pi-build-baseline.md); the owner's answer sk-q-4792c6ab98413bd1, point 1, says to fix gate and lock time where it lives, here.
## Touches
scripts/gate.sh, the lock the builds use, and how dispatch briefs tell builds to gate, if that changes (proposed to the skills coordinator, not edited here).
## Leaves alone
What the gate checks: no check is dropped or weakened to save time.
## How to check
Gate wait per build, before and after, from build records or a replay of the same set of builds: median and worst wait drop, and every gate still runs every check.
## Risk or cost
Medium: concurrent gates compete for CPU and the shared cargo target; the load guard and nice settings must still hold.
## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
