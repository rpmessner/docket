---
id: docket-nwi.7
title: "Ranking rule prototype with a replay of last week's queue"
type: decision
status: closed
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.1","docket-nwi.3","docket-nwi.4","docket-nwi.5","docket-nwi.6","docket-nwi.8"]
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:prototype"]
created: 2026-12-18
closed: 2026-12-19
close_reason: "Replay done; owner accepted all seven follow-ups (lending, total 8, stalled frees, wait history, child Go clock, project order, tie-breaks)."
---

## For you
Prototype the ranking rule and replay last week's queue through it.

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
Write the ranking rule as a table (inputs, ordered tiers, tie-breaks, grant effects) and a pure step, then replay last week's Go queue (from docket-nwi.1's data) to show which tickets would have started when, compared with what actually happened. The owner reacts to the replay. Needs docket-nwi.3 through docket-nwi.6 settled.

## Notes
- 2026-12-19 user: 2026-12-19 owner (docket-q-8a4413e01f1d961b): yes to all seven. 1) Lend an empty guaranteed slot to the next ranked project until its own project has work; a borrowed build is never stopped, and the owner project gets the next free slot first. 2) Total stays 8 (limit 5 + 3 guaranteed) with lending. 3) A build counts as running only while its turn is working; a stopped, quota-waiting or reportless-ended build frees its slot, and its resume ranks as finishing work. 4) Docket records a per-machine, append-only wait history: startable, waiting for slot, got slot, freed. 5) A child's Go clock starts at the later of its epic's Go and its filing day. 6) Project order docket > skills > dotfiles until changed in the window. 7) Later tiers order finishing work too; ticket ID is the final tie-break.
