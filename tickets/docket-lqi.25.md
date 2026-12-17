---
id: docket-lqi.25
title: "work_mac window says Herdr is unavailable when its replies are just slow"
type: bug
status: in_progress
priority: 2
parent: docket-lqi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: null
close_reason: null
---

## For you
On work_mac, Docket's window shows your coordinators and their Focus buttons whenever Herdr is running. Today (at 1f3b796e), after a clean coordinator replacement, the window says Herdr is unavailable for every project on repeated refreshes, while `docket coordinator` on the command line finds the new coordinator.

## Why now
Reported by work_mac's docket session on 2026-12-17. Its measurements: five CLI probes in a clean app-like environment took 211 to 247 ms each; the core Herdr snapshot has a single 250 ms deadline; and each local `get` also runs a separate passive macOS server status probe. So the window's read likely exceeds the deadline on the Mac (more terminals, or timer delays in the background), and a late read is reported as Herdr being down. Suspected, not proven.

## Touches
The Herdr snapshot deadline and the per-terminal reads in the window (core `herdr` snapshot, the Mac server status probe from pull request 296). Reproduce first with a fake hc whose replies take about 240 ms per call and a dozen terminals; show the window reading unavailable. Then: one status probe per snapshot rather than per get, a deadline sized for the whole snapshot (or per call), and a slow read reported as slow or retried rather than "Herdr unavailable".

## Leaves alone
Routing rules and the far-machine lookup (docket-v2q.4).

## How to check
- The slow fake hc reproduction shows Herdr unavailable before and the live coordinators after.
- A truly stopped Herdr still reads unavailable.
- On work_mac (via the Mac routine, owner OK for install), the window shows the coordinators after a coordinator replacement.

## Risk or cost
A longer deadline delays the window's refresh when Herdr really is down; keep it bounded. Medium.

## Visual change
No

## Notes
- 2026-12-17 user: 2026-12-17 work_mac (t28): CLI affected too: docket capacity --json returned running=null ('running count unknown') 3/3 at ~0.30 s with 23 live local terminals; another coordinator's go-state reports 'Terminals were not read'. The same hc ls + 23 gets take 182-200 ms without docket; a server status before every call pushes it past 250 ms. t28 offers to retest capacity on a reviewed build.
