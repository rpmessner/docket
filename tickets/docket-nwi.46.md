---
id: docket-nwi.46
title: "Builds paused by an owner stop keep their slots and freeze the queue"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-22
closed: 2026-12-23
close_reason: "merged #561 as da70e6da0be303563c95ea115c11ee4e71e6e39f"
stage: "end"
---

## For you
When you pause builds, the paused builds give up their build slots, so the queue doesn't freeze behind them and resuming is a decision you make, not something the window waits on.

## Why now
Owner paused all builds 2026-12-21 21:02 ("Stop everything") while the desktop was at load 48 and the Omarchy menus were stuck. Coordinators stopped and held 15 builds. The next afternoon `docket capacity --json` reported running 11 of limit 10, status "limit reached", every running entry a held build, so nothing in the queue (docket-e7x.4 at place 3, docket-nwi.43 at 5, fm-0v5.10, dot-t1g) could start. The owner asked "are we stuck at all? feels like we're not moving".

## Touches
How the slot read counts a build held on an owner stop instruction (instruction --stop, hold reason "held since the stop") against the global and shared slots, and how capacity/the window shows paused builds separately from running ones.

## Leaves alone
The stop instruction itself, the build limit control, ordinary holds that wait on another ticket (see the hold-drops-slot-queue behaviour), and slot ranking.

## How to check
Pause a running build by owner stop; `docket capacity --json` no longer counts it in `running`, lists it as paused, and the next queued ticket gets the freed slot. Resuming it re-queues it with its place restored.

## Risk or cost
Medium. Resuming many paused builds at once can re-create the overload that caused the pause; the resume path needs to respect the limit rather than start all of them.

## Visual change
No
