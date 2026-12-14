---
id: docket-0dt
title: "Build concurrency is nobody's decision: no limit means unlimited, and coordinators invent their own"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "With no global limit, capacity reports global limit unset with no slots and no next ids; check warns; the window asks the owner to set the limit and says when approved work waits for it; slots count distinct tickets; gate exits 0. Open: install stops new builds everywhere until the owner sets a number; resource rules for the brief template and gate are not part of this."
---

## Why
Owner, 2026-12-14: "why if none of these docket tickets are blocking any others are we only working one? ... it is a gap in our process I would like to remediate."

What happened the same day: no build limit was configured, so `docket capacity` reported unlimited and dispatch says to launch everything capacity allows. Six builds plus one build running three test suites at once took the machine to load 77. The coordinator then swung to one build at a time, a private rule recorded only in hold reasons, and unblocked approved work sat idle. Nothing in the process says how many builds this machine can take, and nothing makes a build behave under load.

## Gaps
1. An unset limit silently means unlimited. The window shows "no limit configured" as a neutral fact.
2. Capacity counts builds, not machine load: one build can still start a parallel test loop.
3. Brief template and gate have no resource rules (low priority, capped compiler jobs, no parallel suites).
4. A coordinator that holds for capacity with no limit set is applying a number nobody chose.

## What to decide and build
See the question on this ticket. Candidates: docket check and the window warn when no limit is set, and capacity refuses to call that unlimited; a default limit derived from the machine (cores); resource rules in the dispatch brief template and `scripts/gate.sh` (skills repo for the template); dispatch forbids capacity holds when no limit is set.

## Notes
- 2026-12-14 user: Owner decision 2026-12-14 (docket-q-cccb6f786563f52c): set a number. The owner picks a global limit in the window (Builds button); coordinators fill exactly that many slots; docket warns while none is set. To build: check and the window warn when no limit is set; dispatch stops treating unset as unlimited and stops private capacity holds; resource rules in the brief template and gate.
- 2026-12-14 user: Seen 2026-12-14: capacity counted docket-dnc.37.28 twice because the build opened a scratch terminal carrying the same ticket label. With a real limit, a build scratch terminal would use up a slot. Count distinct ticket IDs, or exclude scratch=1 terminals.
