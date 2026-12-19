---
id: docket-nwi.5
title: "The fair-share rule between projects"
type: decision
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-18
closed: 2026-12-18
close_reason: "One guaranteed slot per project with startable Go work, met by running builds; longest-waiting project first; caps optional; finishing work outranks the guarantee."
---

## For you
Decide the fair-share rule between projects.

## Why now
A decision on the build-slot map (docket-nwi).

## Touches
Nothing: this ticket records a decision.

## Leaves alone
Code. Decisions only.

## How to check
The answer is noted here and summarised on the map.

## Risk or cost
One session.

## Visual change
No

## Details

### Question
What does 'at least one slot per project with waiting approved work' mean exactly: which projects count (only ones with Go tickets that are ready now?), what if there are more such projects than slots, does the guaranteed slot count against that project's other work, and do the per-project caps (repo_limit) stay, go, or become the shares?

## Notes
- 2026-12-18 user: Owner answer (docket-q-280a93c0d245c84f): yes to all five. 1) A project counts when it has at least one Go ticket that could start now (ready, not held, not waiting on the owner). 2) Each counting project is guaranteed one slot, met by any of its builds already running, so it isn't an extra slot. Spare slots go by global rank. 3) With more counting projects than free slots, the project that has waited longest since its last build start goes first. 4) Per-project caps (repo_limit) stay as an optional ceiling applied after the guarantee; none by default. 5) Finishing work outranks the guarantee for the last free slot; the guarantee is met at the next one.
