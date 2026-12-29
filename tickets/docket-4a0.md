---
id: docket-4a0
title: "Check lanes stay shut while the machine is half idle"
type: bug
status: closed
priority: 0
parent: null
blocked_by: []
related: ["docket-nwi"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-27
closed: 2026-12-28
close_reason: "Merged in #651: gate slots from processor use"
stage: "review"
---

## For you
Docket runs up to three check runs at once whenever the machine has room. Today it often drops to one while the processor is nearly half idle.

## How to check
With several check runs waiting and a game open, two or three run at once and the desktop stays smooth. With the processor really full, only one runs.

## Visual change
No

## Details
`scripts/gate_slot.py` opens lanes 2 and 3 only while the one-minute load average is below the number of cores (`usable`). Load average is not processor use: it also counts low-priority work and bursts of short processes.

Measured on 2026-12-27 at 17:07 EST on 16 cores: load 20.9, one gate running and six queued, the oldest for over an hour. A sample over about a minute shortly after: 41% idle, 16% low-priority work, load falling from 19.7 to 15.3, with World of Warcraft open. Today's docket gate receipts show a median of 14 minutes of work and 26 with the wait.

- [ ] Reproduce first: high load average with idle cores keeps the extra lanes shut
- [ ] Decide from real processor use over a short window (`/proc/stat`), counting low-priority gate work as room that is already spoken for, and memory pressure as a reason to stay shut
- [ ] A lane that just opened counts before the next one opens, so three don't start on one idle reading
- [ ] Lane 1 always works, order of arrival stays, and a platform without `/proc` keeps today's rule
- [ ] Gates keep running at the lowest priority
- [ ] Report how many lanes were open over one busy hour, before and after

## Notes
- 2026-12-27 docket: Backlog: Deferred by request
