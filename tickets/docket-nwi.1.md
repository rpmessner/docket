---
id: docket-nwi.1
title: "What docket already knows for ranking waiting work across projects"
type: decision
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:research"]
created: 2026-12-18
closed: 2026-12-18
close_reason: "Inventory done: per-project ranking by priority and ID only; rounds and design rounds bypass next; wait history isn't recorded."
---

## For you
Research: what docket already knows that could rank waiting work across projects, and what it lacks.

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
Inventory the inputs docket and dispatch already have for ranking waiting work across the projects on this machine: priority, Go time, deps and blocked_by, holds and their wait targets (count of tickets waiting on each), fix-round and resume state (loop.md, stage logs), design rounds, pickup and capacity (crates/docket-core/src/capacity.rs, pickup.rs; ready_go_with_live), how docket finds the other projects (config), and how coordinators read 'next' (dispatch go-queue.md, launch.md). Measure from the last week's records: how long Go tickets waited for a slot, per project, and how often a waiting ticket was a fix round or an unblocker. Draw 'Now' as a flow. Local sources only.

## Notes
- 2026-12-18 user: Research done: builds/docket-nwi.1/report.md. Today each project ranks alone by priority then ID; the running count is shared but each project's next can list the same free slot. Fix rounds, resumes and design rounds start whenever remaining > 0, outside next; --self builds don't count in running. Docket has Fix rounds, stage, holds and blocked_by but ranks on none of them. It doesn't record when a ticket became ready or waited for a slot, Go history after close, released holds, or running-count history. Go to start over 7 days: docket median 0.26 h, p90 54 h; skills 0.02 h / 2.9 h; dotfiles 0.01 h / 1.4 h. Unblockers: docket 18 of 108 Go tickets, skills 6 of 54. 19 hand-made holds used docket-sh3.7 as a stand-in slot-wait target; fixed 2026-12-19 (5 released to waiting_for_slot, 14 picture rounds re-held on a free-slot condition).
